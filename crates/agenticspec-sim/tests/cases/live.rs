//! `sim run --live`: the baseline at the experiment's first seed streamed before the search, the
//! shown run after it, each event with the replay records of its moment, through the feed of
//! `ui serve` on 127.0.0.1; `result.json` the same bytes as without it.

use super::common::{ARCH, PROFILE, experiment_yaml, scratch};
use agenticspec_sim::event_log::{jsonl, log as event_log};
use agenticspec_sim::live::{self, END_EVENT, STREAMS};
use agenticspec_sim::{Experiment, cli};
use agenticspec_ui::serve::Feed;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::net::{Shutdown, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const TOKEN: &str = "live-test";
/// Simulated seconds per second: fast enough that pacing costs the test nothing.
const FAST: f64 = 1e9;

/// The small architecture, its profile and an experiment of it in `dir`; the experiment's path.
fn experiment_in(dir: &Path) -> PathBuf {
    std::fs::write(dir.join("small.yaml"), ARCH).unwrap();
    std::fs::write(dir.join("small-profile.yaml"), PROFILE).unwrap();
    std::fs::write(dir.join("exp.yaml"), experiment_yaml("fit", 6, 256)).unwrap();
    dir.join("exp.yaml")
}

/// What the run writes to its log, shared with the test while it runs.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Log {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }

    /// The address of the live line, once the run has printed it (within 30 s).
    fn url(&self) -> String {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let text = self.text();
            if let Some(line) = text
                .lines()
                .find(|l| l.starts_with("agenticspec sim: live on "))
            {
                return line["agenticspec sim: live on ".len()..].to_string();
            }
            assert!(Instant::now() < deadline, "no live line: {text}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// `sim run --live` of the experiment at `exp` into `out` on its own thread.
fn start(
    exp: &Path,
    out: &Path,
    feed: &Feed,
    linger: Duration,
    log: &Log,
) -> JoinHandle<Result<Value, cli::Refusal>> {
    let (exp, out, log) = (exp.to_path_buf(), out.to_path_buf(), log.clone());
    let options = live::Options {
        pace: FAST,
        linger,
        token: TOKEN.to_string(),
        feed: feed.clone(),
    };
    std::thread::spawn(move || {
        let mut log = log;
        cli::run_live(&exp, &out, Some(2), true, options, &mut log)
    })
}

/// One message of a stream: its id (empty for none), its event and its data.
#[derive(Debug, Clone)]
struct Message {
    id: String,
    event: String,
    data: String,
}

/// A client of one stream: its messages arrive on a channel, read on a thread of their own.
struct Client {
    stream: TcpStream,
    messages: Receiver<Message>,
}

impl Client {
    fn connect(url: &str, channel: &str, cursor: Option<u64>) -> Client {
        let rest = url.strip_prefix("http://").unwrap().trim_end_matches('/');
        assert!(rest.starts_with("127.0.0.1:"), "{url}");
        let s = TcpStream::connect(rest).unwrap();
        let architecture = "small";
        let mut head = format!(
            "GET /ingress/operator/scopes/{architecture}/api/channels/{channel} HTTP/1.1\r\nHost: {rest}\r\nAuthorization: Bearer {TOKEN}\r\nAccept: text/event-stream\r\n"
        );
        if let Some(c) = cursor {
            head.push_str(&format!("Last-Event-ID: {c}\r\n"));
        }
        head.push_str("\r\n");
        (&s).write_all(head.as_bytes()).unwrap();
        let reader = s.try_clone().unwrap();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut lines = BufReader::new(reader).lines().map_while(Result::ok);
            for line in lines.by_ref() {
                if line.is_empty() {
                    break;
                }
            }
            let mut m = Message {
                id: String::new(),
                event: String::new(),
                data: String::new(),
            };
            let mut data: Vec<String> = Vec::new();
            for line in lines {
                if line.is_empty() {
                    if !data.is_empty() {
                        m.data = data.join("\n");
                        if tx.send(m.clone()).is_err() {
                            return;
                        }
                    }
                    data.clear();
                    m.id.clear();
                    m.event.clear();
                } else if let Some(v) = line.strip_prefix("id: ") {
                    m.id = v.to_string();
                } else if let Some(v) = line.strip_prefix("event: ") {
                    m.event = v.to_string();
                } else if let Some(v) = line.strip_prefix("data: ") {
                    data.push(v.to_string());
                }
            }
        });
        Client {
            stream: s,
            messages: rx,
        }
    }

    /// The messages that arrive within `wait`.
    fn within(&self, wait: Duration) -> Vec<Message> {
        let deadline = Instant::now() + wait;
        let mut out = Vec::new();
        while let Ok(m) = self
            .messages
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        {
            out.push(m);
        }
        out
    }

    /// The messages up to and with the end marker, within 30 s.
    fn to_end(&self) -> Vec<Message> {
        let deadline = Instant::now() + Duration::from_secs(30);
        let mut out = Vec::new();
        loop {
            let m = self
                .messages
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .unwrap_or_else(|_| panic!("no end marker after {} messages", out.len()));
            let end = m.event == END_EVENT;
            out.push(m);
            if end {
                return out;
            }
        }
    }

    fn close(self) {
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}

/// The event lines of a stream's messages, without the end marker.
fn lines(messages: &[Message]) -> Vec<String> {
    messages
        .iter()
        .filter(|m| m.event != END_EVENT)
        .map(|m| {
            m.data
                .split_once('\n')
                .map_or(m.data.as_str(), |(l, _)| l)
                .to_string()
        })
        .collect()
}

/// The replay records of a stream's messages, joined in the order received: each part's counts
/// and spend, and the crossings.
fn records(messages: &[Message]) -> Value {
    let mut parts = serde_json::Map::new();
    let mut crossings: Vec<Value> = Vec::new();
    for m in messages {
        let r: Value = if m.event == END_EVENT {
            serde_json::from_str::<Value>(&m.data).unwrap()["records"].clone()
        } else {
            serde_json::from_str(m.data.split_once('\n').unwrap().1).unwrap()
        };
        for (name, s) in r["parts"].as_object().unwrap() {
            let p = parts
                .entry(name.clone())
                .or_insert_with(|| json!({"counts": [], "spend": []}));
            for key in ["counts", "spend"] {
                let list = p[key].as_array_mut().unwrap();
                list.extend(s[key].as_array().unwrap().iter().cloned());
            }
        }
        crossings.extend(r["crossings"].as_array().unwrap().iter().cloned());
    }
    json!({"parts": parts, "crossings": crossings})
}

fn text_lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_string).collect()
}

#[test]
fn a_live_run_streams_the_baseline_held_after_10_events_then_the_shown_run_as_written() {
    let dir = scratch("live-stream");
    let exp = experiment_in(&dir);
    let feed = Feed::new(&STREAMS);
    feed.hold_after(10);
    let log = Log::default();
    let run = start(&exp, &dir.join("live"), &feed, Duration::ZERO, &log);
    let url = log.url();
    assert!(
        url.starts_with("http://127.0.0.1:") && url.ends_with('/'),
        "{url}"
    );
    assert!(
        feed.wait_held(Duration::from_secs(30)),
        "the run never held"
    );

    // Held after its first 10 events: a client receives those, seq 1 to 10, and nothing more.
    let baseline = Client::connect(&url, STREAMS[0], None);
    let shown = Client::connect(&url, STREAMS[1], None);
    let mut first = Vec::new();
    while first.len() < 10 {
        let m = baseline
            .messages
            .recv_timeout(Duration::from_secs(5))
            .unwrap_or_else(|_| panic!("{} of 10 events", first.len()));
        first.push(m);
    }
    first.extend(baseline.within(Duration::from_millis(300)));
    let ids: Vec<&str> = first.iter().map(|m| m.id.as_str()).collect();
    let want: Vec<String> = (1..=10).map(|n| n.to_string()).collect();
    assert_eq!(ids, want);
    assert!(shown.within(Duration::from_millis(50)).is_empty());

    // Released, the rest, each stream closed by its end marker after its last event.
    feed.release();
    first.extend(baseline.to_end());
    let shown_messages = shown.to_end();
    baseline.close();
    shown.close();
    let answer = run.join().unwrap().unwrap();
    assert_eq!(
        answer["events"].as_u64(),
        Some(lines(&shown_messages).len() as u64)
    );
    for (name, messages) in [(STREAMS[0], &first), (STREAMS[1], &shown_messages)] {
        let (end, events) = messages.split_last().unwrap();
        assert_eq!(end.event, END_EVENT, "{name}");
        assert!(events.iter().all(|m| m.event != END_EVENT), "{name}");
        let seqs: Vec<u64> = events.iter().map(|m| m.id.parse().unwrap()).collect();
        let want: Vec<u64> = (1..=events.len() as u64).collect();
        assert_eq!(seqs, want, "{name}");
        let end: Value = serde_json::from_str(&end.data).unwrap();
        assert_eq!(end["stream"], name);
        assert_eq!(end["events"].as_u64(), Some(events.len() as u64), "{name}");
    }

    // The baseline stream is the event log of the baseline at the first seed, line for line.
    let e = Experiment::load(&exp).unwrap();
    let b = e.baseline_shown().unwrap();
    let want = jsonl(&event_log(&b.architecture, &b.run.timeline).unwrap());
    assert!(want.lines().count() > 10);
    assert_eq!(lines(&first), text_lines(&want));

    // The shown stream is events.jsonl, line for line, and its records are those of the run
    // replay.json marks as the one events.jsonl holds.
    let written = std::fs::read_to_string(dir.join("live/events.jsonl")).unwrap();
    assert_eq!(lines(&shown_messages), text_lines(&written));
    let replay: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("live/replay.json")).unwrap())
            .unwrap();
    let run = replay["runs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["events"] == true)
        .unwrap();
    let got = records(&shown_messages);
    assert_eq!(got["crossings"], run["crossings"]);
    let parts = run["parts"].as_object().unwrap();
    assert_eq!(
        got["parts"].as_object().unwrap().keys().collect::<Vec<_>>(),
        parts.keys().collect::<Vec<_>>()
    );
    for (name, series) in parts {
        assert_eq!(got["parts"][name]["counts"], series["counts"], "{name}");
        assert_eq!(got["parts"][name]["spend"], series["spend"], "{name}");
    }
    // That result.json and the other files are the same bytes as without --live is held on the
    // command line (`run_live_prints_its_address_first_and_exits_0_with_the_files_of_a_plain_run`).
}

#[test]
fn a_client_after_the_end_gets_both_streams_and_the_run_ends_when_it_leaves() {
    let dir = scratch("live-late");
    let exp = experiment_in(&dir);
    let feed = Feed::new(&STREAMS);
    feed.hold_after(0);
    let log = Log::default();
    let run = start(&exp, &dir.join("out"), &feed, Duration::from_secs(30), &log);
    // The address is printed before the first event is streamed.
    let url = log.url();
    assert!(
        feed.wait_held(Duration::from_secs(30)),
        "the run never held"
    );
    assert_eq!(feed.appended(), 0);
    feed.release();
    let deadline = Instant::now() + Duration::from_secs(30);
    while !feed.ended() {
        assert!(Instant::now() < deadline, "the run did not end");
        std::thread::sleep(Duration::from_millis(20));
    }
    for name in STREAMS {
        let c = Client::connect(&url, name, None);
        let messages = c.to_end();
        let seqs: Vec<u64> = messages[..messages.len() - 1]
            .iter()
            .map(|m| m.id.parse().unwrap())
            .collect();
        assert!(!seqs.is_empty(), "{name}");
        assert_eq!(seqs, (1..=seqs.len() as u64).collect::<Vec<_>>(), "{name}");
        c.close();
    }
    // The last client gone, the run ends long before its 30 s of linger.
    let left = Instant::now();
    while !run.is_finished() {
        assert!(
            left.elapsed() < Duration::from_secs(5),
            "the run outlived its last client"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    run.join().unwrap().unwrap();
}

#[test]
fn with_no_client_a_live_run_ends_after_its_linger() {
    let dir = scratch("live-linger");
    let exp = experiment_in(&dir);
    let feed = Feed::new(&STREAMS);
    let log = Log::default();
    let run = start(&exp, &dir.join("out"), &feed, Duration::from_secs(1), &log);
    let deadline = Instant::now() + Duration::from_secs(30);
    while !feed.ended() {
        assert!(Instant::now() < deadline, "the run did not end");
        std::thread::sleep(Duration::from_millis(5));
    }
    let ended = Instant::now();
    run.join().unwrap().unwrap();
    let took = ended.elapsed();
    assert!(
        took >= Duration::from_millis(900) && took < Duration::from_secs(5),
        "{took:?}"
    );
    assert_eq!(feed.clients(), 0);
}
