//! `agenticspec sim run --live`: the run streamed to the replay page while the simulator runs,
//! through the feed of `agenticspec ui serve` ([`agenticspec_ui::serve::Feed`]) on 127.0.0.1.
//!
//! The shown run is known only after the search, so two streams are sent: `baseline`, the
//! baseline at the experiment's first seed ([`Experiment::baseline_shown`]), before the search
//! starts, and `shown`, the run `events.jsonl` holds, after it. Each event is the line
//! [`crate::event_log`] writes for it, with its `seq` as the cursor, sent at its simulated time
//! divided by the pace, and the replay records ([`crate::replay_file`]) of its moment: each
//! part's changes of counts the line made, the spend charged since the event before it, and the
//! crossings that start with it. Records after the last event go with the stream's end marker.
//! Joined in the order sent, a stream's records are its run in `replay.json`.
//!
//! Streaming reads recorded runs and draws nothing: `result.json` is the same bytes without it.

use crate::Experiment;
use crate::event_log::{Event, LOG, log as event_log};
use crate::search::Shown;
use crate::sim::RunOut;
use agenticspec_ui::plane::Plane;
use agenticspec_ui::serve::{self, At, Feed, FeedEvent, Fixtures, Served};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::time::{Duration, Instant};

/// The streams of a live run, in the order they are sent.
pub const STREAMS: [&str; 2] = ["baseline", "shown"];

/// The event that ends a stream.
pub const END_EVENT: &str = serve::END_EVENT;

/// The pace by default: simulated seconds per second of wall time.
pub const PACE: f64 = 60.0;

/// The ingress the feed is served at, as `ui serve` serves the operator's.
const INGRESS: &str = "operator";

/// How a live run is served.
#[derive(Debug, Clone)]
pub struct Options {
    /// Simulated seconds per second of wall time.
    pub pace: f64,
    /// How long the server stays after both streams ended when no client is connected.
    pub linger: Duration,
    /// The token every request of the feed carries; the page sets it as its cookie.
    pub token: String,
    /// The feed the run appends to.
    pub feed: Feed,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            pace: PACE,
            linger: Duration::ZERO,
            token: serve::random_token(),
            feed: Feed::new(&STREAMS),
        }
    }
}

/// A live run while it is served.
pub struct Live {
    served: Served,
    feed: Feed,
    pace: f64,
    linger: Duration,
    url: String,
}

/// The events of a recorded run as the log writes them, each with the replay records of its
/// moment, and the records after the last event.
pub fn moments(
    architecture: &Value,
    run: &RunOut,
    horizon: f64,
) -> Result<(Vec<(Event, Value)>, Value), String> {
    let events = event_log(architecture, &run.timeline)?;
    let doc = crate::replay_file::run(architecture, run, horizon)?;
    let times: Vec<f64> = events.iter().map(|e| e.t_seconds).collect();
    let n = events.len();
    // The first moment at or after `t`: the event, or `n` for after the last one.
    let first_at = |t: f64| times.partition_point(|x| *x < t);
    let mut parts: Vec<BTreeMap<String, [Vec<Value>; 2]>> = vec![BTreeMap::new(); n + 1];
    let mut crossings: Vec<Vec<Value>> = vec![Vec::new(); n + 1];
    let names: Vec<String> = doc["parts"]
        .as_object()
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default();
    for name in &names {
        let series = &doc["parts"][name];
        for (k, key) in ["counts", "spend"].into_iter().enumerate() {
            let mut slot = 0;
            for point in series[key].as_array().into_iter().flatten() {
                let seq = if key == "counts" {
                    point[3].as_u64().unwrap_or(0)
                } else {
                    0
                };
                let own = match usize::try_from(seq) {
                    Ok(s) if s >= 1 && s <= n => s - 1,
                    _ => first_at(point[0].as_f64().unwrap_or(0.0)),
                };
                slot = own.max(slot);
                parts[slot].entry(name.clone()).or_default()[k].push(point.clone());
            }
        }
    }
    let mut slot = 0;
    for c in doc["crossings"].as_array().into_iter().flatten() {
        let own = match c[5].as_u64().and_then(|s| usize::try_from(s).ok()) {
            Some(s) if s >= 1 && s <= n => s - 1,
            _ => first_at(c[2].as_f64().unwrap_or(0.0)),
        };
        slot = own.max(slot);
        crossings[slot].push(c.clone());
    }
    let record = |i: usize| {
        let mut p = Map::new();
        // The first moment names every part, so a reader knows them all from the start.
        let every = i == 0;
        for name in &names {
            match parts[i].get(name) {
                Some([counts, spend]) => {
                    p.insert(name.clone(), json!({"counts": counts, "spend": spend}));
                }
                None if every => {
                    p.insert(name.clone(), json!({"counts": [], "spend": []}));
                }
                None => {}
            }
        }
        json!({"parts": p, "crossings": crossings[i]})
    };
    let out = events
        .into_iter()
        .enumerate()
        .map(|(i, e)| (e, record(i)))
        .collect();
    Ok((out, record(n)))
}

impl Live {
    /// Serves the page of the experiment's architecture and the feed on 127.0.0.1 at a port the
    /// system picks, and prints the address to `log`.
    ///
    /// # Errors
    ///
    /// No port can be bound.
    pub fn start(e: &Experiment, options: Options, log: &mut dyn Write) -> Result<Live, String> {
        let architecture = e.architecture["architecture"]
            .as_str()
            .unwrap_or("architecture")
            .to_string();
        let events: BTreeSet<&str> = LOG.iter().map(|x| x.event).collect();
        let doc = json!({
            "format": crate::replay_file::FORMAT,
            "architecture": architecture,
            "horizon_seconds": e.horizon,
            "runs": [],
            "live": {
                "feed": format!(
                    "{}{}{architecture}/api/channels/",
                    serve::root_of(INGRESS).trim_start_matches('/'),
                    agenticspec_ui::interface::scope_prefix()
                ),
                "streams": STREAMS,
                "events": events,
            },
        });
        let page = agenticspec_render::architecture::page_live(&e.architecture, &doc.to_string());
        let plane = Plane {
            ingress: INGRESS.to_string(),
            architecture,
            parts: Vec::new(),
            across: Vec::new(),
            channels: Vec::new(),
            views: BTreeSet::new(),
            commands: BTreeSet::new(),
            feeds: BTreeSet::new(),
            ports: Vec::new(),
            shapes: BTreeMap::new(),
        };
        let served = Served::start(
            plane,
            vec![("index.html".to_string(), page.into_bytes())],
            Fixtures::live(options.feed.clone()),
            serve::Options {
                port: 0,
                token: options.token,
                faults: serve::Faults::default(),
            },
        )
        .map_err(|err| format!("127.0.0.1: {err}"))?;
        let url = format!("{}/", served.url());
        let _ = writeln!(log, "agenticspec sim: live on {url}");
        let _ = log.flush();
        Ok(Live {
            served,
            feed: options.feed,
            pace: options.pace,
            linger: options.linger,
            url,
        })
    }

    /// The address of the page, `http://127.0.0.1:<port>/`.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Streams a recorded run as `stream`, each event at its simulated time divided by the pace,
    /// then the stream's end marker.
    ///
    /// # Errors
    ///
    /// The run has a timeline kind the event log refuses.
    pub fn stream(&self, stream: &str, shown: &Shown, horizon: f64) -> Result<(), String> {
        let (events, tail) = moments(&shown.architecture, &shown.run, horizon)?;
        let count = events.len();
        let started = Instant::now();
        for (e, records) in events {
            let due = Duration::try_from_secs_f64(e.t_seconds.max(0.0) / self.pace)
                .unwrap_or(Duration::MAX);
            if let Some(wait) = due.checked_sub(started.elapsed()) {
                std::thread::sleep(wait);
            }
            let at = At {
                part: e.part.clone(),
                instance: e.instance.and_then(|c| u32::try_from(c + 1).ok()),
            };
            self.feed.append(
                stream,
                FeedEvent {
                    seq: e.seq,
                    event: e.event.to_string(),
                    data: format!("{}\n{records}", e.line()),
                    at,
                },
            );
        }
        self.feed.end(
            stream,
            json!({"stream": stream, "events": count, "records": tail}).to_string(),
        );
        Ok(())
    }

    /// Streams the baseline of the experiment at its first seed.
    ///
    /// # Errors
    ///
    /// The baseline cannot be built or its run has a kind the event log refuses.
    pub fn baseline(&self, e: &Experiment) -> Result<(), String> {
        let b = e.baseline_shown()?;
        self.stream(STREAMS[0], &b, e.horizon)
    }

    /// Waits until no client is connected (at once when the last one leaves, or after the
    /// linger when none came), then stops serving.
    pub fn finish(self) {
        self.feed.wait_done(self.linger);
        drop(self.served);
    }
}
