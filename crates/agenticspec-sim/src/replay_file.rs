//! The replay file of a simulated experiment (`agenticspec-sim-replay/1`, `replay.json`): for each
//! recorded run (a variant at a seed), each part's queue length, busy count and spend over
//! simulated time, and each link crossing (from part, to part, start, end, subject key). The page
//! of the run plays it back over the architecture graph and reads only this file.
//!
//! Queue and busy counts follow the items of the run's timeline: a task, a build's claim, a
//! trigger's firing. Each moment of a kind in [`MOVES`] puts its item somewhere: waiting at a
//! part, worked by a part, or gone. An item waits at or is worked by one part at a time; a part's
//! queue length is the number of items waiting at it, its busy count the number it works. Spend is
//! the cost the simulator charged a part, as it charged it. A crossing runs over a link from the
//! moment an item is sent to a part until it leaves that part; model calls and firings, which no
//! timeline moment carries, cross as the port uses of the run record them, overlapping calls on
//! one link drawn as one crossing.
//!
//! Writing the file changes no result: it reads recorded runs and draws nothing.

use crate::event_log::entry_of;
use crate::search::{Experiment, Shown};
use crate::sim::{PortUse, RunOut, Stamp};
use rayon::prelude::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};

/// The format of the file.
pub const FORMAT: &str = "agenticspec-sim-replay/1";

/// The file `agenticspec sim run --events` writes beside `result.json` and `events.jsonl`.
pub const FILE: &str = "replay.json";

/// The kinds of the timeline that move an item: each line of `events.jsonl` written for one of
/// them has a counter change or a crossing of its own in the replay, named by its `seq`.
pub const MOVES: &[&str] = &[
    "task_arrived",
    "task_started",
    "task_reworked",
    "task_failed",
    "merge_conflict",
    "task_claimed",
    "review_started",
    "task_rejected",
    "task_handed",
    "posted",
    "task_done",
    "duplicate_dropped",
    "build_queued",
    "build_started",
    "build_done",
    "build_killed",
    "question_asked",
    "trigger_fired",
    "firing_started",
    "firing_skipped",
];

/// The kinds that end a question's crossing.
const ANSWERS: &[&str] = &["question_answered", "question_defaulted"];

/// Where an item is: waiting at a part, or worked by it.
#[derive(Debug, Clone, PartialEq)]
enum At {
    Queue(String),
    Busy(String),
}

impl At {
    fn part(&self) -> &str {
        match self {
            At::Queue(p) | At::Busy(p) => p,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Space {
    Task,
    Claim,
    Firing,
    Question,
}

impl Space {
    fn entity(self) -> &'static str {
        match self {
            Space::Task => "task",
            Space::Claim => "claim",
            Space::Firing => "firing",
            Space::Question => "question",
        }
    }
}

type Item = (Space, usize);

/// One crossing as written: from, to, start, end, subject key, seq.
#[derive(Debug, Clone)]
struct Crossing {
    from: String,
    to: String,
    /// The part the item was sent to.
    dest: String,
    start: f64,
    end: Option<f64>,
    subject: String,
    seq: u64,
}

/// The links of an architecture, by their two ends.
struct Links<'a> {
    links: Vec<(&'a str, &'a str, &'a str)>,
}

impl<'a> Links<'a> {
    fn of(architecture: &'a Value) -> Self {
        let links = architecture["links"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|l| {
                Some((
                    l["from"].as_str()?,
                    l["to"].as_str()?,
                    l["carries"].as_str().unwrap_or(""),
                ))
            })
            .collect();
        Links { links }
    }

    /// The link between `a` and `b`, as drawn: `(from, to)` in the link's own direction.
    fn between(&self, a: &str, b: &str) -> Option<(String, String)> {
        let found = self
            .links
            .iter()
            .find(|(f, t, _)| *f == a && *t == b)
            .or_else(|| self.links.iter().find(|(f, t, _)| *f == b && *t == a))?;
        Some((found.0.to_string(), found.1.to_string()))
    }

    /// The part a link from `part` carrying `carries` leads to; with `back`, where one to it
    /// comes from.
    fn linked(&self, part: &str, carries: &str, back: bool) -> Option<String> {
        self.links.iter().find_map(|(f, t, c)| {
            let (near, far) = if back { (t, f) } else { (f, t) };
            (*near == part && *c == carries).then(|| far.to_string())
        })
    }
}

/// The counts of one part and its series of changes.
#[derive(Default)]
struct Part {
    queue: u64,
    busy: u64,
    counts: Vec<Value>,
    spend: Vec<(f64, f64)>,
}

struct Builder<'a> {
    links: Links<'a>,
    parts: BTreeMap<String, Part>,
    at: HashMap<Item, At>,
    crossings: Vec<Crossing>,
    /// The open crossing of each item, by its place in `crossings`.
    open: HashMap<Item, usize>,
    /// The worker part each task was last claimed done at.
    claimed_at: HashMap<usize, String>,
}

impl Builder<'_> {
    fn part(&mut self, name: &str) -> &mut Part {
        self.parts.entry(name.to_string()).or_default()
    }

    /// Moves `item` to `to` at `t` for line `seq`: the parts it leaves and enters each get a
    /// change of their counts; a crossing it leaves the destination of ends.
    fn go(&mut self, item: Item, to: Option<At>, t: f64, seq: u64) {
        let from = match &to {
            Some(a) => self.at.insert(item, a.clone()),
            None => self.at.remove(&item),
        };
        if from == to {
            return;
        }
        if let Some(c) = self.open.get(&item).copied()
            && to
                .as_ref()
                .is_none_or(|a| a.part() != self.crossings[c].dest)
        {
            self.crossings[c].end = Some(t);
            self.open.remove(&item);
        }
        let mut touched: Vec<String> = Vec::new();
        for (a, step) in [(&from, -1i64), (&to, 1)] {
            let Some(a) = a else { continue };
            let p = self.part(a.part());
            let n = match a {
                At::Queue(_) => &mut p.queue,
                At::Busy(_) => &mut p.busy,
            };
            *n = n.saturating_add_signed(step);
            if !touched.iter().any(|x| x == a.part()) {
                touched.push(a.part().to_string());
            }
        }
        for name in touched {
            let p = self.part(&name);
            let point = json!([t, p.queue, p.busy, seq]);
            p.counts.push(point);
        }
    }

    /// Opens a crossing of `item` sent from `from` to `to` when a link joins them, written in
    /// the link's direction; it ends when the item leaves `to` (or a question is answered), and
    /// an open crossing of the item ends now.
    fn cross(&mut self, item: Item, from: &str, to: &str, t: f64, seq: u64) {
        let Some((f, d)) = self.links.between(from, to) else {
            return;
        };
        if let Some(c) = self.open.remove(&item) {
            self.crossings[c].end = Some(t);
        }
        self.crossings.push(Crossing {
            from: f,
            to: d,
            dest: to.to_string(),
            start: t,
            end: None,
            subject: format!("{}-{}", item.0.entity(), item.1),
            seq,
        });
        self.open.insert(item, self.crossings.len() - 1);
    }

    fn holder(&self, item: Item) -> Option<String> {
        self.at.get(&item).map(|a| a.part().to_string())
    }

    fn stamp(&mut self, s: &Stamp, seq: u64) {
        let t = s.t;
        let p = s.part.clone();
        let task = s.task.map(|n| (Space::Task, n));
        let subject = |space| s.subject.map(|n| (space, n));
        match s.kind {
            "task_arrived" | "task_failed" | "merge_conflict" => {
                if let Some(i) = task {
                    self.go(i, Some(At::Queue(p)), t, seq);
                }
            }
            "task_started" | "task_reworked" | "review_started" => {
                if let Some(i) = task {
                    self.go(i, Some(At::Busy(p)), t, seq);
                }
            }
            "task_claimed" => {
                if let Some(i) = task {
                    self.claimed_at.insert(i.1, p.clone());
                    let r = self.links.linked(&p, "review", false).unwrap_or(p.clone());
                    self.cross(i, &p, &r, t, seq);
                    self.go(i, Some(At::Queue(r)), t, seq);
                }
            }
            "task_rejected" => {
                if let Some(i) = task {
                    let w = self
                        .claimed_at
                        .get(&i.1)
                        .cloned()
                        .or_else(|| self.links.linked(&p, "review", true))
                        .unwrap_or(p.clone());
                    self.cross(i, &p, &w, t, seq);
                    self.go(i, Some(At::Queue(w)), t, seq);
                }
            }
            "task_handed" | "posted" => {
                if let Some(i) = task {
                    if let Some(h) = self.holder(i) {
                        self.cross(i, &h, &p, t, seq);
                    }
                    self.go(i, Some(At::Queue(p)), t, seq);
                }
            }
            "task_done" | "duplicate_dropped" => {
                if let Some(i) = task {
                    self.go(i, None, t, seq);
                }
            }
            "build_queued" | "build_started" => {
                if let Some(i) = subject(Space::Claim) {
                    if !self.at.contains_key(&i)
                        && let Some(h) = task.and_then(|w| self.holder(w))
                    {
                        self.cross(i, &h, &p, t, seq);
                    }
                    let to = if s.kind == "build_queued" {
                        At::Queue(p)
                    } else {
                        At::Busy(p)
                    };
                    self.go(i, Some(to), t, seq);
                }
            }
            "build_done" | "build_killed" => {
                if let Some(i) = subject(Space::Claim) {
                    self.go(i, None, t, seq);
                }
            }
            "trigger_fired" => {
                if let Some(i) = subject(Space::Firing) {
                    self.go(i, Some(At::Queue(p)), t, seq);
                }
            }
            "firing_started" | "firing_skipped" => {
                if let Some(i) = subject(Space::Firing) {
                    self.go(i, None, t, seq);
                }
            }
            "question_asked" => {
                if let Some(i) = subject(Space::Question)
                    && let Some(to) = self.links.linked(&p, "question", false)
                {
                    self.cross(i, &p, &to, t, seq);
                }
            }
            k if ANSWERS.contains(&k) => {
                if let Some(i) = subject(Space::Question)
                    && let Some(c) = self.open.remove(&i)
                {
                    self.crossings[c].end = Some(t);
                }
            }
            _ => {}
        }
    }
}

/// The crossings of the port uses no timeline moment carries: model calls through a gateway or
/// straight to a model, and the firings of triggers. Overlapping uses of one link are one
/// crossing; each is written without a subject and without a line (`seq` 0).
fn use_crossings(links: &Links<'_>, uses: &[PortUse], horizon: f64) -> Vec<Crossing> {
    let mut by_link: BTreeMap<(String, String), Vec<(f64, f64)>> = BTreeMap::new();
    for u in uses {
        let to = match u.port {
            "model.inference" => match u.within.and_then(|w| uses.get(w)) {
                Some(call) => call.part.clone(),
                None => match &u.to {
                    Some(t) => t.clone(),
                    None => continue,
                },
            },
            "gateway.call" | "trigger.firing" => match &u.to {
                Some(t) => t.clone(),
                None => continue,
            },
            _ => continue,
        };
        if let Some(link) = links.between(&u.part, &to) {
            by_link
                .entry(link)
                .or_default()
                .push((u.begin, u.end.min(horizon)));
        }
    }
    let mut out = Vec::new();
    for ((from, to), mut spans) in by_link {
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut merged: Vec<(f64, f64)> = Vec::new();
        for (a, b) in spans {
            match merged.last_mut() {
                Some(last) if a <= last.1 => last.1 = last.1.max(b),
                _ => merged.push((a, b)),
            }
        }
        for (a, b) in merged {
            if b > a {
                out.push(Crossing {
                    from: from.clone(),
                    to: to.clone(),
                    dest: to.clone(),
                    start: a,
                    end: Some(b),
                    subject: String::new(),
                    seq: 0,
                });
            }
        }
    }
    out
}

/// One recorded run of `architecture` (its resolved, flattened document) as the replay holds it:
/// `parts` (each part's `counts`, `[t, queue, busy, seq]` from `t` on, and `spend`, `[t, usd]`
/// from `t` on; `seq` is the line of `events.jsonl` the change is for, 0 for none) and
/// `crossings` (`[from, to, start, end, subject key, seq]`, by start). Refuses a kind of the
/// timeline the event log refuses.
pub fn run(architecture: &Value, out: &RunOut, horizon: f64) -> Result<Value, String> {
    let mut b = Builder {
        links: Links::of(architecture),
        parts: BTreeMap::new(),
        at: HashMap::new(),
        crossings: Vec::new(),
        open: HashMap::new(),
        claimed_at: HashMap::new(),
    };
    if let Some(parts) = architecture["parts"].as_object() {
        for name in parts.keys() {
            b.part(name);
        }
    }
    let mut seq = 0u64;
    for s in &out.timeline {
        let block = architecture["parts"][s.part.as_str()]["block"].as_str();
        if entry_of(s.kind, block)?.is_none() {
            continue;
        }
        seq += 1;
        b.stamp(s, seq);
    }
    for m in &out.spend {
        let t = m.t.min(horizon);
        let p = b.part(&m.part);
        match p.spend.last_mut() {
            Some(last) if last.0 == t => last.1 = m.total,
            _ => p.spend.push((t, m.total)),
        }
    }
    let mut crossings = b.crossings;
    crossings.extend(use_crossings(&b.links, &out.uses, horizon));
    crossings.sort_by(|a, c| a.start.total_cmp(&c.start));
    let parts: serde_json::Map<String, Value> = b
        .parts
        .into_iter()
        .map(|(name, p)| {
            let spend: Vec<Value> = p.spend.iter().map(|(t, s)| json!([t, s])).collect();
            (name, json!({"counts": p.counts, "spend": spend}))
        })
        .collect();
    let crossings: Vec<Value> = crossings
        .into_iter()
        .map(|c| {
            json!([
                c.from,
                c.to,
                c.start,
                c.end.unwrap_or(horizon).max(c.start),
                c.subject,
                c.seq
            ])
        })
        .collect();
    Ok(json!({"parts": parts, "crossings": crossings}))
}

/// The replay of an experiment's result: the baseline and the shown variant (the best, else the
/// baseline), each at every seed of the experiment, recorded in full. The shown variant at the
/// first seed is `shown`, the run `events.jsonl` holds, marked `events: true`.
pub fn document(e: &Experiment, shown: &Shown) -> Result<Value, String> {
    let last = shown.variants.len().saturating_sub(1);
    let jobs: Vec<(usize, u64)> = (0..shown.variants.len())
        .flat_map(|v| (0..e.seeds).map(move |s| (v, s)))
        .collect();
    let runs: Vec<Result<Value, String>> = jobs
        .par_iter()
        .map(|&(v, s)| {
            let variant = &shown.variants[v];
            let events = v == last && s == 0;
            let mut r = if events {
                run(&shown.architecture, &shown.run, e.horizon)?
            } else {
                let (arch, seed, out) = e.recorded(&variant.params, s)?;
                let mut r = run(&arch, &out, e.horizon)?;
                r["seed"] = json!(seed);
                r
            };
            if events {
                r["seed"] = json!(shown.seed);
            }
            let mut head = json!({
                "variant": variant.id,
                "label": variant.label,
                "seed_index": s,
                "seed": r["seed"].clone(),
                "events": events,
            });
            head["parts"] = r["parts"].take();
            head["crossings"] = r["crossings"].take();
            Ok(head)
        })
        .collect();
    let runs: Vec<Value> = runs.into_iter().collect::<Result<_, _>>()?;
    Ok(json!({
        "format": FORMAT,
        "architecture": shown.architecture["architecture"].as_str().unwrap_or("architecture"),
        "horizon_seconds": e.horizon,
        "runs": runs,
    }))
}
