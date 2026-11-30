//! `agenticspec ui serve`: the default control plane of one architecture on fixtures, with no
//! runtime. It answers the runtime interface (`ui/runtime.openapi.yaml`) under the operator
//! ingress, `{url}/ingress/operator/scopes/{architecture}[/{part}[/{instance}]]`, and serves the
//! operator app `agenticspec ui build` writes for the same architecture at `/`, its `config.json`
//! pointing at those routes. When the contract gives a UI to another ingress too (a `ui` export,
//! `design/ingress.md` I10), each such ingress gets its own app at `{url}/ingress/{ingress}/` and
//! its own plane below `{url}/ingress/{ingress}/scopes/`, scoped to its interface; the operator
//! app is then served at `{url}/ingress/operator/` too:
//!
//! - R1 answers each view of the plane (see [`crate::plane`]) with the rows of the panels'
//!   fixture file (`ui/views/fixtures/<view>.json`) at every scope of the architecture;
//! - R2 plays the channel scripts (`ui/views/fixtures/scripts/`): a level's channel plays every
//!   script, one after the other, a block's channel its own, each event the operator ingress
//!   carries once, with its position as the cursor; a reconnect with `Last-Event-ID` gets the
//!   events after it. The retention (`ui/views/source/retention.json`) names, per channel as
//!   served, the cursor of the first event it still holds: a level's channel joins several
//!   scripts under one cursor, so the retention is the channel's, never a script's. The events
//!   before it are not sent, and a reconnect that needs one is answered 410 `cursor_expired`;
//! - R6 describes the plane's architecture: every part of the plane in scope with its copies and
//!   the surface of the blocks of the ports the contract binds to it (`Plane::ports`), each view,
//!   command and feed marked served as R1, R4 and R2 answer it, the ingress with every operation,
//!   and the retention of each channel that no longer holds its first events;
//! - R4 records each command (`GET /fixture/commands` lists them) and answers the outcome
//!   `ui/views/source/outcomes.json` scripts for it, `{"row": null}` when none does;
//! - R5 allows every command of the plane at every scope: per ingress, only the commands of that
//!   ingress's plane.
//!
//! Those files are built into the binary as one compact file, [`BUNDLE_FILE`] (written by
//! `agenticspec ui panels` with [`write_bundle`], held by `ui panels --check`), so a released
//! binary serves with no checkout ([`Fixtures::embedded`]); `--fixtures <dir>` reads a consumer's
//! own directory instead ([`Fixtures::from_dir`]).
//!
//! With `--sim <profile>` it answers a simulator run instead ([`Fixtures::replay`], built by
//! `agenticspec_sim::replay`): R1 answers each view from the state the run's events left, each
//! row only at the scopes of the parts its events happened at, and an empty list for a view the
//! run says nothing about; R2 replays the run's event log in order, each event at the scopes of
//! its part, with the log's `seq` as the cursor, every event held; R4, R5 and R6 stay as on
//! fixtures, with no scripted outcome. Every plane (the operator UI's, the control plane's, each other ingress's)
//! answers from the one run, kept to its own views, channels and feeds.
//!
//! `agenticspec sim run --live` serves a run the simulator appends to while it runs
//! ([`Fixtures::live`], a [`Feed`]): R2 serves each stream of the run as the channel of its name,
//! with the stream's `seq` as the cursor, each event as it is appended, and an end marker
//! ([`END_EVENT`]) after the last event of an ended stream.
//!
//! A row or event whose top-level `scope` field holds a scope of the architecture is answered
//! only at that scope and the scopes above it, on fixtures and on a run alike
//! ([`interface::named_in_scope`]). Every view of the plane is served, so the server never
//! answers `view_not_served`.
//!
//! It listens on 127.0.0.1 only and answers only a request whose `Host` is `127.0.0.1` or
//! `localhost`. Every request of the interface carries the token, as `Authorization: Bearer` or
//! the session cookie, which the server sets when it serves the app's page.
//!
//! [`Faults`] makes it break one obligation at a time, so a test proves that
//! `agenticspec ui conform --architecture` notices.

use std::collections::BTreeMap;
use std::io::{self, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::interface::{self, Ordered};
use crate::plane::Plane;
use crate::source::{json_files, read_json};
use crate::wire::{self, Request};

/// The base path of the operator ingress; the scopes are below `{ROOT}/scopes/`.
pub const ROOT: &str = "/ingress/operator";
/// The prefix of the base path of every ingress, `/ingress/{ingress}`.
pub const INGRESS_PREFIX: &str = "/ingress/";

/// The base path of the ingress `ingress`, `/ingress/{ingress}`: its app is served at it with a
/// `/` after it, its interface below `{root}/scopes/`.
pub fn root_of(ingress: &str) -> String {
    format!("{INGRESS_PREFIX}{ingress}")
}
/// The path the control-plane UI is served below, beside the operator app at `/`.
pub const CONTROL_PATH: &str = "/control/";
/// The port when none is named, the default `root` of `ui/runtime.openapi.yaml`.
pub const PORT: u16 = 7430;
/// The panels' fixtures below the repository root.
pub const FIXTURES: &str = "ui/views/fixtures";
/// The scripted outcomes of the commands below the repository root.
pub const OUTCOMES_FILE: &str = "ui/views/source/outcomes.json";
/// Where the record of the commands is read.
pub const RECORD: &str = "/fixture/commands";
/// The grant R5 names for every command it allows.
pub const GRANT: &str = "fixture-allows-every-action";

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Outcome {
    command: String,
    #[serde(default)]
    input: Option<Map<String, Value>>,
    #[serde(default)]
    accepted: Option<Value>,
    #[serde(default)]
    refused: Option<Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OutcomesFile {
    format: String,
    outcomes: Vec<Outcome>,
}

#[derive(Deserialize)]
struct ViewFile {
    view: String,
    rows: Vec<Ordered>,
}

#[derive(Deserialize)]
struct ScriptEntry {
    event: String,
    payload: Value,
}

#[derive(Deserialize)]
struct ScriptFile {
    channel: String,
    events: Vec<ScriptEntry>,
}

/// The fixtures built into the binary, below the repository root: every view fixture, every
/// channel script and the outcomes in one compact file (`agenticspec ui panels` writes it).
pub const BUNDLE_FILE: &str = "ui/views/serve.fixtures.json";
/// The format of [`BUNDLE_FILE`].
pub const BUNDLE_FORMAT: &str = "agenticspec-serve-fixtures/1";
/// The bytes of [`BUNDLE_FILE`] this binary was built with.
pub const BUNDLE: &str = include_str!("../../../ui/views/serve.fixtures.json");
/// The outcomes file in a directory named with `ui serve --fixtures`.
pub const DIR_OUTCOMES: &str = "outcomes.json";
/// The retention of the channels below the repository root: the first cursor each channel, as
/// served, still holds.
pub const RETENTION_FILE: &str = "ui/views/source/retention.json";
/// The format of [`RETENTION_FILE`].
pub const RETENTION_FORMAT: &str = "agenticspec-channel-retention/1";
/// The retention file in a directory named with `ui serve --fixtures` (optional).
pub const DIR_RETENTION: &str = "retention.json";

/// The retention of the channels: by channel as served (a level's channel or a block's), the
/// cursor of the first event it still holds. A channel not named holds every event.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RetentionFile {
    format: String,
    retained_from: BTreeMap<String, u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BundleFile {
    format: String,
    #[allow(dead_code)]
    sources_sha256: String,
    views: Vec<ViewFile>,
    scripts: Vec<ScriptFile>,
    outcomes: OutcomesFile,
    #[serde(default)]
    retention: Option<RetentionFile>,
}

/// What the server answers from: the panels' rows by view, the channel scripts in the order of
/// their files, the scripted outcomes and the retention of the channels; or a simulator run.
#[derive(Debug, Clone, PartialEq)]
pub struct Fixtures {
    views: BTreeMap<String, Vec<Ordered>>,
    scripts: Vec<Script>,
    outcomes: Vec<Outcome>,
    /// The first cursor each channel still holds, by channel as served.
    retention: BTreeMap<String, u64>,
    replay: Option<Replay>,
    /// A run appended to while it is served: each of its streams is a channel.
    feed: Option<Feed>,
}

/// The event R2 sends after the last event of a stream of a [`Feed`], once the stream is ended.
pub const END_EVENT: &str = "end";

/// One event of a stream of a [`Feed`] as R2 sends it: its cursor, its event name, its data
/// (lines R2 sends as they are) and where it happened.
#[derive(Debug, Clone, PartialEq)]
pub struct FeedEvent {
    /// The cursor: 1 for the first event of the stream.
    pub seq: u64,
    pub event: String,
    pub data: String,
    pub at: At,
}

/// A run the simulator appends to while the server serves it (`sim run --live`): named streams,
/// each the channel of its name, each event appended once in the order of its `seq`, and an end
/// marker ([`END_EVENT`]) once the stream is ended. A client gets every event of the stream from
/// its first, or after its `Last-Event-ID`, then each event as it is appended, then the end
/// marker; the connection stays open until the client leaves.
///
/// [`Feed::hold_after`] is a hook for tests: the append after the first `n` events waits until
/// [`Feed::release`].
#[derive(Clone, Default)]
pub struct Feed(Arc<FeedShared>);

#[derive(Default)]
struct FeedShared {
    state: Mutex<FeedState>,
    changed: std::sync::Condvar,
}

#[derive(Default)]
struct FeedState {
    streams: Vec<FeedStream>,
    /// The clients connected to any stream.
    clients: usize,
    /// Appends wait while this many events are appended.
    hold: Option<usize>,
    /// An append waits at the hold.
    waiting: bool,
    appended: usize,
}

struct FeedStream {
    name: String,
    events: Vec<FeedEvent>,
    end: Option<String>,
}

impl std::fmt::Debug for Feed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = self.lock();
        let streams: Vec<(&str, usize, bool)> = s
            .streams
            .iter()
            .map(|x| (x.name.as_str(), x.events.len(), x.end.is_some()))
            .collect();
        f.debug_struct("Feed").field("streams", &streams).finish()
    }
}

impl PartialEq for Feed {
    fn eq(&self, other: &Feed) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// A client of a stream while it is connected.
struct Connected<'a>(&'a Feed);

impl Drop for Connected<'_> {
    fn drop(&mut self) {
        let mut s = self.0.lock();
        s.clients = s.clients.saturating_sub(1);
        self.0.0.changed.notify_all();
    }
}

impl Feed {
    /// A feed of the streams `names`, each empty and open.
    pub fn new(names: &[&str]) -> Feed {
        let feed = Feed::default();
        feed.lock().streams = names
            .iter()
            .map(|n| FeedStream {
                name: (*n).to_string(),
                events: Vec::new(),
                end: None,
            })
            .collect();
        feed
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, FeedState> {
        self.0.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn has(&self, stream: &str) -> bool {
        self.lock().streams.iter().any(|s| s.name == stream)
    }

    /// Appends `event` to `stream`, after waiting while the feed is held; an unknown stream
    /// takes nothing.
    pub fn append(&self, stream: &str, event: FeedEvent) {
        let mut s = self.lock();
        while s.hold.is_some_and(|n| s.appended >= n) {
            s.waiting = true;
            self.0.changed.notify_all();
            s = self.0.changed.wait(s).unwrap_or_else(|e| e.into_inner());
        }
        s.waiting = false;
        if let Some(x) = s.streams.iter_mut().find(|x| x.name == stream) {
            x.events.push(event);
            s.appended += 1;
        }
        self.0.changed.notify_all();
    }

    /// Ends `stream`: its end marker carries `data`.
    pub fn end(&self, stream: &str, data: String) {
        let mut s = self.lock();
        if let Some(x) = s.streams.iter_mut().find(|x| x.name == stream) {
            x.end = Some(data);
        }
        self.0.changed.notify_all();
    }

    /// Whether every stream is ended.
    pub fn ended(&self) -> bool {
        self.lock().streams.iter().all(|s| s.end.is_some())
    }

    /// The events appended so far, over every stream.
    pub fn appended(&self) -> usize {
        self.lock().appended
    }

    /// The clients connected now.
    pub fn clients(&self) -> usize {
        self.lock().clients
    }

    /// A test hook: the append after the first `n` events of the feed waits until [`Feed::release`].
    pub fn hold_after(&self, n: usize) {
        self.lock().hold = Some(n);
    }

    /// Lets every held append go on, and every later one.
    pub fn release(&self) {
        self.lock().hold = None;
        self.0.changed.notify_all();
    }

    /// Whether an append waits at the hold within `timeout`.
    pub fn wait_held(&self, timeout: Duration) -> bool {
        let deadline = std::time::Instant::now() + timeout;
        let mut s = self.lock();
        while !s.waiting {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            if left.is_zero() {
                return false;
            }
            s = self
                .0
                .changed
                .wait_timeout(s, left)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
        true
    }

    /// Waits until every stream is ended, then until no client is connected: at once when the
    /// last one leaves, or after `linger` when none came.
    pub fn wait_done(&self, linger: Duration) {
        let mut s = self.lock();
        while !s.streams.iter().all(|x| x.end.is_some()) {
            s = self.0.changed.wait(s).unwrap_or_else(|e| e.into_inner());
        }
        let deadline = std::time::Instant::now() + linger;
        let mut seen = false;
        loop {
            if s.clients > 0 {
                seen = true;
                s = self.0.changed.wait(s).unwrap_or_else(|e| e.into_inner());
                continue;
            }
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            if seen || left.is_zero() {
                return;
            }
            s = self
                .0
                .changed
                .wait_timeout(s, left)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
    }

    fn connect(&self) -> Connected<'_> {
        self.lock().clients += 1;
        self.0.changed.notify_all();
        Connected(self)
    }

    /// The events of `stream` from the `from`th on and its end marker unless `end_sent`, after
    /// waiting up to `wait` while there is neither.
    fn since(
        &self,
        stream: &str,
        from: usize,
        end_sent: bool,
        wait: Duration,
    ) -> (Vec<FeedEvent>, Option<String>) {
        let deadline = std::time::Instant::now() + wait;
        let mut s = self.lock();
        loop {
            let Some(x) = s.streams.iter().find(|x| x.name == stream) else {
                return (Vec::new(), None);
            };
            let fresh = x.events.get(from..).unwrap_or_default();
            let end = x.end.as_ref().filter(|_| !end_sent);
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            if !fresh.is_empty() || end.is_some() || left.is_zero() {
                return (fresh.to_vec(), end.cloned());
            }
            s = self
                .0
                .changed
                .wait_timeout(s, left)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
    }
}

/// Where an event of a replayed run happened: a part by its path, and the copy of the part
/// (1 for the first) when a copy made it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct At {
    pub part: String,
    pub instance: Option<u32>,
}

impl At {
    /// Whether a scope holds what happened here: the architecture holds everything, a part what
    /// happened at it or at a part nested in it, a copy what that copy made.
    fn within(&self, part: Option<&str>, instance: Option<u32>) -> bool {
        match (part, instance) {
            (None, _) => true,
            (Some(p), None) => {
                self.part == p
                    || self
                        .part
                        .strip_prefix(p)
                        .is_some_and(|rest| rest.starts_with('.'))
            }
            (Some(p), Some(i)) => self.part == p && self.instance == Some(i),
        }
    }
}

/// One event of a replayed run, as R2 sends it.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplayEvent {
    /// The cursor: the event's `seq` in the run's event log.
    pub seq: u64,
    /// The block event's qualified name.
    pub event: String,
    pub payload: Value,
    pub at: At,
}

/// One row of a view of a replayed run, with every place an event of its entity happened.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplayRow {
    pub row: Ordered,
    pub at: Vec<At>,
}

/// A simulator run as the server answers it: the rows the run's events leave in each view, its
/// events in the order of the log, and the channels of the blocks (a block's channel carries the
/// events of its domain).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Replay {
    pub views: BTreeMap<String, Vec<ReplayRow>>,
    pub events: Vec<ReplayEvent>,
    pub channels: std::collections::BTreeSet<String>,
}

/// The JSON files of the view fixtures and of the channel scripts below the repository root,
/// each sorted, and the outcomes file: what [`bundle`] reads.
fn sources(root: &Path) -> Result<Vec<(String, std::path::PathBuf)>, String> {
    let named = |p: std::path::PathBuf| {
        let rel = p
            .strip_prefix(root)
            .map_or_else(|_| p.display().to_string(), |r| r.display().to_string())
            .replace('\\', "/");
        (rel, p)
    };
    let mut out: Vec<_> = json_files(&root.join(FIXTURES))?
        .into_iter()
        .map(named)
        .collect();
    out.extend(
        json_files(&root.join(FIXTURES).join("scripts"))?
            .into_iter()
            .map(named),
    );
    out.push((OUTCOMES_FILE.to_string(), root.join(OUTCOMES_FILE)));
    out.push((RETENTION_FILE.to_string(), root.join(RETENTION_FILE)));
    Ok(out)
}

/// `text` without the whitespace between JSON tokens; strings are kept byte for byte.
fn minify(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let (mut in_string, mut escaped) = (false, false);
    for c in text.chars() {
        if in_string {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
        } else if c == '"' {
            in_string = true;
            out.push(c);
        } else if !c.is_ascii_whitespace() {
            out.push(c);
        }
    }
    out
}

/// The text of [`BUNDLE_FILE`] from the fixtures below the repository root: each view fixture
/// and each channel script as its file holds it, in the order of the files, the outcomes and the
/// retention, without whitespace between tokens, with the sha256 of the lines `<sha256>  <path>`
/// of every file read.
///
/// # Errors
///
/// A file cannot be read, or the bundle does not read back as the fixtures of the files.
pub fn bundle(root: &Path) -> Result<String, String> {
    let files = sources(root)?;
    let mut digest = String::new();
    let (mut views, mut scripts) = (Vec::new(), Vec::new());
    let (mut outcomes, mut retention) = (String::new(), String::new());
    for (rel, path) in &files {
        let bytes = std::fs::read(path).map_err(|e| format!("{rel}: {e}"))?;
        digest.push_str(&format!("{}  {rel}\n", crate::operator::sha256(&bytes)));
        let text = minify(&String::from_utf8_lossy(&bytes));
        if rel == OUTCOMES_FILE {
            outcomes = text;
        } else if rel == RETENTION_FILE {
            retention = text;
        } else if rel.starts_with(&format!("{FIXTURES}/scripts/")) {
            scripts.push(text);
        } else {
            views.push(text);
        }
    }
    let text = format!(
        "{{\"format\":\"{BUNDLE_FORMAT}\",\"sources_sha256\":\"{}\",\"views\":[{}],\"scripts\":[{}],\"outcomes\":{outcomes},\"retention\":{retention}}}\n",
        crate::operator::sha256(digest.as_bytes()),
        views.join(","),
        scripts.join(","),
    );
    if Fixtures::parse_bundle(&text)? != Fixtures::load(root)? {
        return Err(format!(
            "{BUNDLE_FILE}: does not read back as the fixtures it is written from"
        ));
    }
    Ok(text)
}

/// Writes [`BUNDLE_FILE`] below the repository root, or with `check` compares it with a fresh
/// bundle.
///
/// # Errors
///
/// A source cannot be read, the file cannot be written, or with `check` it differs (its sources
/// changed since it was written, or it was edited).
pub fn write_bundle(root: &Path, check: bool) -> Result<(), String> {
    let fresh = bundle(root)?;
    let path = root.join(BUNDLE_FILE);
    if !check {
        return std::fs::write(&path, &fresh).map_err(|e| format!("{BUNDLE_FILE}: {e}"));
    }
    let held = std::fs::read_to_string(&path).map_err(|e| format!("{BUNDLE_FILE}: {e}"))?;
    if held == fresh {
        return Ok(());
    }
    let digest = |t: &str| {
        serde_json::from_str::<Value>(t)
            .ok()
            .and_then(|v| v["sources_sha256"].as_str().map(String::from))
    };
    let why = if digest(&held) == digest(&fresh) {
        "differs from a fresh bundle of the same sources"
    } else {
        "was written from other sources than the current fixtures and outcomes"
    };
    Err(format!(
        "{BUNDLE_FILE}: {why}. Generated files are never edited: run task ui:panels"
    ))
}

impl Fixtures {
    /// Reads the fixtures below the repository root `root`: the view fixtures and channel
    /// scripts of [`FIXTURES`], the outcomes of [`OUTCOMES_FILE`] and the retention of
    /// [`RETENTION_FILE`].
    ///
    /// # Errors
    ///
    /// A file cannot be read, is not the JSON it should be, or an outcome is not exactly one of
    /// `accepted` and `refused` (a refusal naming its `error`).
    pub fn load(root: &Path) -> Result<Fixtures, String> {
        let dir = root.join(FIXTURES);
        let views = read_views(&dir)?;
        let scripts = read_scripts(&dir.join("scripts"))?;
        let file: OutcomesFile = read_json(&root.join(OUTCOMES_FILE))?;
        let retention: RetentionFile = read_json(&root.join(RETENTION_FILE))?;
        Fixtures::assemble(views, scripts, file, OUTCOMES_FILE)?.retained(retention, RETENTION_FILE)
    }

    /// The fixtures built into this binary ([`BUNDLE`]).
    ///
    /// # Panics
    ///
    /// The built-in bundle does not read; a test holds it against the files it is written from.
    pub fn embedded() -> Fixtures {
        Fixtures::parse_bundle(BUNDLE).expect("the fixtures built into the binary")
    }

    /// The fixtures of a directory a consumer names with `ui serve --fixtures`: one
    /// `<view>.json` per view (`{view, rows}`), the channel scripts in `scripts/`
    /// (`{channel, events}`, optional), the outcomes in `outcomes.json`
    /// (`agenticspec-command-outcomes/1`, optional) and the retention in `retention.json`
    /// ([`RETENTION_FORMAT`], optional).
    ///
    /// # Errors
    ///
    /// The directory holds no view fixture, or a file cannot be read or is not the JSON it
    /// should be.
    pub fn from_dir(dir: &Path) -> Result<Fixtures, String> {
        let views = read_views(dir)?;
        if views.is_empty() {
            return Err(format!(
                "{}: holds no view fixture (<view>.json)",
                dir.display()
            ));
        }
        let scripts_dir = dir.join("scripts");
        let scripts = if scripts_dir.is_dir() {
            read_scripts(&scripts_dir)?
        } else {
            Vec::new()
        };
        let outcomes_path = dir.join(DIR_OUTCOMES);
        let file = if outcomes_path.exists() {
            read_json(&outcomes_path)?
        } else {
            OutcomesFile {
                format: "agenticspec-command-outcomes/1".to_string(),
                outcomes: Vec::new(),
            }
        };
        let fixtures =
            Fixtures::assemble(views, scripts, file, &outcomes_path.display().to_string())?;
        let retention_path = dir.join(DIR_RETENTION);
        if !retention_path.exists() {
            return Ok(fixtures);
        }
        let retention: RetentionFile = read_json(&retention_path)?;
        fixtures.retained(retention, &retention_path.display().to_string())
    }

    /// The fixtures with the retention of `file`, read from `shown`.
    fn retained(mut self, file: RetentionFile, shown: &str) -> Result<Fixtures, String> {
        if file.format != RETENTION_FORMAT {
            return Err(format!(
                "{shown}: format {} is not {RETENTION_FORMAT}",
                file.format
            ));
        }
        self.retention = file.retained_from;
        Ok(self)
    }

    fn parse_bundle(text: &str) -> Result<Fixtures, String> {
        let b: BundleFile =
            serde_json::from_str(text).map_err(|e| format!("{BUNDLE_FILE}: {e}"))?;
        if b.format != BUNDLE_FORMAT {
            return Err(format!(
                "{BUNDLE_FILE}: format {} is not {BUNDLE_FORMAT}",
                b.format
            ));
        }
        let views = b.views.into_iter().map(|v| (v.view, v.rows)).collect();
        let scripts = b.scripts.into_iter().map(script).collect();
        let fixtures = Fixtures::assemble(views, scripts, b.outcomes, BUNDLE_FILE)?;
        match b.retention {
            Some(r) => fixtures.retained(r, BUNDLE_FILE),
            None => Ok(fixtures),
        }
    }

    fn assemble(
        views: BTreeMap<String, Vec<Ordered>>,
        scripts: Vec<Script>,
        file: OutcomesFile,
        shown: &str,
    ) -> Result<Fixtures, String> {
        if file.format != "agenticspec-command-outcomes/1" {
            return Err(format!(
                "{shown}: format {} is not agenticspec-command-outcomes/1",
                file.format
            ));
        }
        for (i, o) in file.outcomes.iter().enumerate() {
            let refusal_named = o
                .refused
                .as_ref()
                .is_none_or(|r| r["error"].as_str().is_some());
            if o.accepted.is_some() == o.refused.is_some() || !refusal_named {
                return Err(format!(
                    "{shown}: outcomes/{i} ({}) holds exactly one of accepted and refused, and a refusal names its error",
                    o.command
                ));
            }
        }
        Ok(Fixtures {
            views,
            scripts,
            outcomes: file.outcomes,
            retention: BTreeMap::new(),
            replay: None,
            feed: None,
        })
    }

    /// A simulator run to answer from instead of fixtures (`ui serve --sim`), with no scripted
    /// outcome.
    pub fn replay(replay: Replay) -> Fixtures {
        Fixtures {
            views: BTreeMap::new(),
            scripts: Vec::new(),
            outcomes: Vec::new(),
            retention: BTreeMap::new(),
            replay: Some(replay),
            feed: None,
        }
    }

    /// A run the simulator appends to while it is served (`sim run --live`): R2 serves each
    /// stream of `feed` as the channel of its name, as it grows; R1 answers no row.
    pub fn live(feed: Feed) -> Fixtures {
        Fixtures {
            feed: Some(feed),
            ..Fixtures::replay(Replay::default())
        }
    }
}

/// A channel script: its channel and its events, each an event name and its payload.
type Script = (String, Vec<(String, Value)>);

fn script(s: ScriptFile) -> Script {
    let events = s.events.into_iter().map(|e| (e.event, e.payload)).collect();
    (s.channel, events)
}

/// The view fixtures of `dir` by view: every `*.json` but [`DIR_OUTCOMES`] and
/// [`DIR_RETENTION`].
fn read_views(dir: &Path) -> Result<BTreeMap<String, Vec<Ordered>>, String> {
    let mut views = BTreeMap::new();
    for p in json_files(dir)? {
        if p.file_name()
            .is_some_and(|n| n == DIR_OUTCOMES || n == DIR_RETENTION)
        {
            continue;
        }
        let v: ViewFile = read_json(&p)?;
        views.insert(v.view, v.rows);
    }
    Ok(views)
}

/// The channel scripts of `dir`, in the order of their files.
fn read_scripts(dir: &Path) -> Result<Vec<Script>, String> {
    json_files(dir)?
        .iter()
        .map(|p| read_json::<ScriptFile>(p).map(script))
        .collect()
}

/// One obligation the server breaks on purpose.
#[derive(Debug, Clone, Default)]
pub struct Faults {
    /// R1 of this view adds to each row a field the view does not declare.
    pub undeclared_field: Option<String>,
    /// A reconnect gets the event of its cursor again.
    pub resend_on_resume: bool,
    /// R5 withholds this command, and R4 still carries it out.
    pub withhold: Option<String>,
    /// A reconnect from a cursor the channel no longer holds is streamed what it still holds,
    /// not answered 410 `cursor_expired`.
    pub stream_expired: bool,
}

/// How the server runs.
#[derive(Debug, Clone)]
pub struct Options {
    /// The port on 127.0.0.1; 0 lets the system pick one.
    pub port: u16,
    /// The token every request of the interface carries.
    pub token: String,
    pub faults: Faults,
}

/// A token nobody can guess, for a server started without one.
pub fn random_token() -> String {
    use std::hash::{BuildHasher, Hasher};
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    (0..2u8)
        .map(|i| {
            let mut h = std::collections::hash_map::RandomState::new().build_hasher();
            h.write_u8(i);
            h.write_u128(now);
            h.write_u32(std::process::id());
            format!("{:016x}", h.finish())
        })
        .collect()
}

/// A running server. Dropping it stops it.
pub struct Served {
    url: String,
    /// The ingress of the first UI, the operator UI at `/`.
    primary: String,
    recorded: Arc<Mutex<Vec<Value>>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Served {
    /// Starts the server on 127.0.0.1 with the files of the operator app `app` (what
    /// [`crate::operator::build_with`] writes for the plane's architecture, `api_base` [`ROOT`]).
    ///
    /// # Errors
    ///
    /// The port cannot be bound.
    pub fn start(
        plane: Plane,
        app: Vec<(String, Vec<u8>)>,
        fixtures: Fixtures,
        options: Options,
    ) -> io::Result<Served> {
        Served::start_with(plane, app, Vec::new(), fixtures, options)
    }

    /// Starts the server as [`Served::start`] does, with the files of the control-plane UI
    /// `control` (what [`crate::operator::build_ui`] writes with the pages across parts) at
    /// [`CONTROL_PATH`] beside the operator app; empty serves none.
    ///
    /// # Errors
    ///
    /// The port cannot be bound.
    pub fn start_with(
        plane: Plane,
        app: Vec<(String, Vec<u8>)>,
        control: Vec<(String, Vec<u8>)>,
        fixtures: Fixtures,
        options: Options,
    ) -> io::Result<Served> {
        Served::start_uis(vec![(plane, app)], control, fixtures, options)
    }

    /// Starts the server as [`Served::start_with`] does with one UI per ingress, each a plane and
    /// the files of its app (what [`crate::operator::build_ingress`] writes with `api_base`
    /// [`root_of`] the ingress): each app at `/ingress/{ingress}/`, its interface below
    /// `/ingress/{ingress}/scopes/`; the first, the operator UI, at `/` too.
    ///
    /// # Errors
    ///
    /// The port cannot be bound, or no UI is given.
    pub fn start_uis(
        uis: Vec<(Plane, AppFiles)>,
        control: Vec<(String, Vec<u8>)>,
        fixtures: Fixtures,
        options: Options,
    ) -> io::Result<Served> {
        if uis.is_empty() {
            return Err(io::Error::other("no UI to serve"));
        }
        let primary = uis[0].0.ingress.clone();
        let listener = TcpListener::bind(("127.0.0.1", options.port))?;
        let url = format!("http://{}", listener.local_addr()?);
        let recorded = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let shared = Arc::new(Shared {
            uis: uis
                .into_iter()
                .map(|(plane, app)| Ui { plane, app })
                .collect(),
            control,
            fixtures,
            token: options.token,
            faults: options.faults,
            recorded: Arc::clone(&recorded),
            stop: Arc::clone(&stop),
        });
        let thread = std::thread::spawn(move || {
            for conn in listener.incoming() {
                if shared.stop.load(Ordering::SeqCst) {
                    return;
                }
                let Ok(conn) = conn else { continue };
                let shared = Arc::clone(&shared);
                std::thread::spawn(move || shared.connection(conn));
            }
        });
        Ok(Served {
            url,
            primary,
            recorded,
            stop,
            thread: Some(thread),
        })
    }

    /// `http://127.0.0.1:<port>`, where the operator app is served.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The root of the runtime interface of the first UI, `{url}/ingress/operator`.
    pub fn interface_root(&self) -> String {
        self.ingress_root(&self.primary)
    }

    /// The root of the runtime interface of the ingress `ingress`, `{url}/ingress/{ingress}`; its
    /// app is served at that root with a `/` after it.
    pub fn ingress_root(&self, ingress: &str) -> String {
        format!("{}{}", self.url, root_of(ingress))
    }

    /// The commands received so far, oldest first: `{ingress, scope, command, input, status}`.
    pub fn recorded(&self) -> Vec<Value> {
        self.recorded.lock().map(|r| r.clone()).unwrap_or_default()
    }

    /// Serves until the process ends.
    pub fn wait(mut self) {
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(addr) = self.url.strip_prefix("http://") {
            let _ = TcpStream::connect(addr);
        }
    }
}

/// The files of an app by name.
pub type AppFiles = Vec<(String, Vec<u8>)>;

/// The UI of one ingress: the plane its interface answers and the files of its app.
struct Ui {
    plane: Plane,
    app: Vec<(String, Vec<u8>)>,
}

struct Shared {
    /// The UIs, the operator UI first.
    uis: Vec<Ui>,
    control: Vec<(String, Vec<u8>)>,
    fixtures: Fixtures,
    token: String,
    faults: Faults,
    recorded: Arc<Mutex<Vec<Value>>>,
    stop: Arc<AtomicBool>,
}

fn error(status: u16, name: &str, message: impl Into<String>) -> (u16, String) {
    (
        status,
        json!({"error": name, "message": message.into()}).to_string(),
    )
}

fn content_type(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|(_, x)| x) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        _ => "application/octet-stream",
    }
}

fn write_bytes(
    out: &mut impl Write,
    status: u16,
    extra: &[(&str, &str)],
    ctype: &str,
    body: &[u8],
) -> io::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {status} {}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n",
        wire::reason(status),
        body.len()
    );
    for (k, v) in extra {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    head.push_str("\r\n");
    out.write_all(head.as_bytes())?;
    out.write_all(body)?;
    out.flush()
}

/// The scope of a request, its part by path.
struct Scope {
    part: Option<String>,
    instance: Option<u32>,
}

impl Shared {
    fn scope_text(plane: &Plane, s: &Scope) -> String {
        interface::scope_path(&plane.architecture, s.part.as_deref(), s.instance)
    }

    fn connection(&self, stream: TcpStream) {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
        let Ok(write) = stream.try_clone() else {
            return;
        };
        let mut reader = BufReader::new(stream);
        let mut out = write;
        let request = match wire::read_request(&mut reader) {
            Ok(r) => r,
            Err(_) => {
                let (s, b) = error(400, "InvalidRequest", "not an HTTP request");
                let _ = wire::write_json(&mut out, s, &[], &b);
                return;
            }
        };
        let _ = self.answer(&request, &mut out);
    }

    /// Whether the request names this host: `127.0.0.1` or `localhost`, any port.
    fn local_host(r: &Request) -> bool {
        r.header("host")
            .map(|h| h.rsplit_once(':').map_or(h, |(name, _)| name))
            .is_some_and(|name| name == "127.0.0.1" || name.eq_ignore_ascii_case("localhost"))
    }

    fn authenticated(&self, r: &Request) -> bool {
        let bearer = r
            .header("authorization")
            .and_then(|v| v.strip_prefix("Bearer "))
            .map(str::trim);
        let name = interface::session_cookie();
        let cookie = r.header("cookie").and_then(|c| {
            c.split(';').find_map(|kv| {
                let (k, v) = kv.trim().split_once('=')?;
                (k == name).then_some(v)
            })
        });
        bearer.or(cookie) == Some(self.token.as_str())
    }

    fn answer(&self, r: &Request, out: &mut TcpStream) -> io::Result<()> {
        if !Self::local_host(r) {
            let (s, b) = error(
                403,
                "ForeignHost",
                "the server answers a request to 127.0.0.1 or localhost only",
            );
            return wire::write_json(out, s, &[], &b);
        }
        let path = r.path.split('?').next().unwrap_or("");
        // Below an ingress: its name and what follows it, `/ingress/{name}[/{below}]`.
        let ingress = path.strip_prefix(INGRESS_PREFIX).map(|rest| {
            rest.split_once('/')
                .map_or((rest, None), |(name, below)| (name, Some(below)))
        });
        if let Some((name, None)) = ingress
            && r.method == "GET"
            && self.ui(name).is_some()
        {
            let location = format!("{}/", root_of(name));
            return write_bytes(out, 308, &[("Location", &location)], "text/plain", b"");
        }
        if let Some((name, Some(below))) = ingress {
            let scopes = format!("/{below}").starts_with(&interface::scope_prefix());
            let file = match below {
                "" => "index.html",
                n => n,
            };
            if r.method == "GET"
                && !scopes
                && let Some(ui) = self.ui(name)
                && ui.app.iter().any(|(n, _)| n == file)
            {
                return self.file(&ui.app, file, r, out);
            }
        }
        if ingress.is_some_and(|(_, below)| below.is_some()) || r.path == RECORD {
            if !self.authenticated(r) {
                let (s, b) = error(
                    401,
                    "Unauthenticated",
                    "send Authorization: Bearer <token> or the session cookie",
                );
                return wire::write_json(out, s, &[("WWW-Authenticate", "Bearer")], &b);
            }
            if r.path == RECORD {
                let list = self.recorded.lock().map(|l| l.clone()).unwrap_or_default();
                return wire::write_json(out, 200, &[], &Value::Array(list).to_string());
            }
            let name = ingress.map_or("", |(n, _)| n);
            let Some(ui) = self.ui(name) else {
                let names: Vec<&str> = self.uis.iter().map(|u| u.plane.ingress.as_str()).collect();
                let (s, b) = error(
                    404,
                    "NoSuchIngress",
                    format!(
                        "{}: no ingress {name} with a UI; served: {}",
                        r.path,
                        names.join(", ")
                    ),
                );
                return wire::write_json(out, s, &[], &b);
            };
            let rest = &r.path[INGRESS_PREFIX.len() + name.len()..];
            return self.interface(&ui.plane, r, rest, out);
        }
        if r.method != "GET" {
            let (s, b) = error(405, "MethodNotAllowed", format!("{} {}", r.method, r.path));
            return wire::write_json(out, s, &[], &b);
        }
        let control_root = CONTROL_PATH.trim_end_matches('/');
        if !self.control.is_empty() && path == control_root {
            return write_bytes(out, 308, &[("Location", CONTROL_PATH)], "text/plain", b"");
        }
        let (files, rest) = match path.strip_prefix(CONTROL_PATH) {
            Some(rest) if !self.control.is_empty() => (&self.control, rest),
            _ => (&self.uis[0].app, path.trim_start_matches('/')),
        };
        let name = match rest {
            "" => "index.html",
            n => n,
        };
        self.file(files, name, r, out)
    }

    /// The UI of the ingress `name`.
    fn ui(&self, name: &str) -> Option<&Ui> {
        self.uis.iter().find(|u| u.plane.ingress == name)
    }

    /// The file `name` of an app; its page sets the session cookie.
    fn file(
        &self,
        files: &[(String, Vec<u8>)],
        name: &str,
        r: &Request,
        out: &mut TcpStream,
    ) -> io::Result<()> {
        let Some((_, bytes)) = files.iter().find(|(n, _)| n == name) else {
            let (s, b) = error(404, "NotFound", format!("{} is no file of the app", r.path));
            return wire::write_json(out, s, &[], &b);
        };
        let cookie = format!(
            "{}={}; Path=/; HttpOnly; SameSite=Strict",
            interface::session_cookie(),
            self.token
        );
        let extra: Vec<(&str, &str)> = if name == "index.html" {
            vec![("Set-Cookie", cookie.as_str())]
        } else {
            Vec::new()
        };
        write_bytes(out, 200, &extra, content_type(name), bytes)
    }

    /// A request below the root of an ingress, `/scopes/{scope}/api/...`.
    fn interface(
        &self,
        plane: &Plane,
        r: &Request,
        path: &str,
        out: &mut TcpStream,
    ) -> io::Result<()> {
        let (scope, rest) = match Self::scope_of(plane, path) {
            Ok(x) => x,
            Err((s, b)) => return wire::write_json(out, s, &[], &b),
        };
        let mut words = rest.splitn(2, '/');
        let (kind, name) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
        let (status, body) = match (r.method.as_str(), kind) {
            ("GET", "views") if !name.is_empty() => self.read(plane, &scope, name),
            ("GET", "channels") if !name.is_empty() => {
                return self.stream(plane, r, &scope, name, out);
            }
            ("POST", "commands") if !name.is_empty() => self.command(plane, r, &scope, name),
            ("GET", "actions") if name.is_empty() => self.actions(plane),
            ("GET", "describe") if name.is_empty() => self.describe(plane, &scope),
            (_, "views" | "channels" | "commands" | "actions" | "describe") => {
                error(405, "MethodNotAllowed", format!("{} {}", r.method, r.path))
            }
            _ => error(
                404,
                "NoSuchPath",
                format!("{} is no path of the interface", r.path),
            ),
        };
        wire::write_json(out, status, &[], &body)
    }

    fn scope_of<'a>(plane: &Plane, path: &'a str) -> Result<(Scope, &'a str), (u16, String)> {
        let prefix = interface::scope_prefix();
        let root = root_of(&plane.ingress);
        let no_scope = || {
            error(
                404,
                "NoSuchScope",
                format!(
                    "{root}{path}: the interface answers below {root}{prefix}{}",
                    plane.architecture
                ),
            )
        };
        let below = path.strip_prefix(&prefix).ok_or_else(no_scope)?;
        let (scope, rest) = below.split_once("/api/").ok_or_else(no_scope)?;
        let segs: Vec<&str> = scope.split('/').collect();
        if segs.len() > 3 || segs[0] != plane.architecture {
            return Err(no_scope());
        }
        let part = match segs.get(1) {
            None => None,
            Some(p) => Some(plane.part(p).ok_or_else(|| {
                error(
                    404,
                    "NoSuchScope",
                    format!("no part {p} in {}", plane.architecture),
                )
            })?),
        };
        let instance = match (segs.get(2), part) {
            (None, _) => None,
            (Some(i), Some(p)) => {
                let n = i
                    .parse::<u32>()
                    .ok()
                    .filter(|n| *n >= 1 && u64::from(*n) <= p.count);
                Some(n.ok_or_else(|| {
                    error(
                        404,
                        "NoSuchScope",
                        format!("part {} runs {} copies, not a copy {i}", p.path, p.count),
                    )
                })?)
            }
            (Some(_), None) => return Err(no_scope()),
        };
        Ok((
            Scope {
                part: part.map(|p| p.path.clone()),
                instance,
            },
            rest,
        ))
    }

    /// The rows of a view at a scope: the fixture's at every scope, or a replayed run's at the
    /// scopes of the places its events happened.
    fn rows(&self, plane: &Plane, scope: &Scope, view: &str) -> Option<Vec<Ordered>> {
        if !plane.views.contains(view) {
            return None;
        }
        let at = Self::scope_text(plane, scope);
        let field = interface::scope_field();
        let named =
            |r: &Ordered| interface::named_in_scope(r.get(&field), &plane.architecture, &at);
        let Some(replay) = &self.fixtures.replay else {
            return self.fixtures.views.get(view).map(|rows| {
                rows.iter()
                    .filter(|r| named(r).unwrap_or(true))
                    .cloned()
                    .collect()
            });
        };
        let rows = replay.views.get(view).map_or_else(Vec::new, |rows| {
            rows.iter()
                .filter(|r| {
                    named(&r.row).unwrap_or_else(|| {
                        r.at.iter()
                            .any(|a| a.within(scope.part.as_deref(), scope.instance))
                    })
                })
                .map(|r| r.row.clone())
                .collect()
        });
        Some(rows)
    }

    fn read(&self, plane: &Plane, scope: &Scope, view: &str) -> (u16, String) {
        let Some(mut rows) = self.rows(plane, scope, view) else {
            return error(
                404,
                "NoSuchView",
                format!("{view} is no view of the control plane"),
            );
        };
        if self.faults.undeclared_field.as_deref() == Some(view) {
            for r in &mut rows {
                r.0.push((
                    "undeclared".into(),
                    json!("a field the view does not declare"),
                ));
            }
        }
        let text = serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into());
        (200, format!("{{\"rows\":{text}}}"))
    }

    /// The events of a channel at a scope, each the plane's ingress carries, in order, each with
    /// its cursor: its position on fixtures, its `seq` in a replayed run's log.
    fn events(
        &self,
        plane: &Plane,
        scope: &Scope,
        channel: &str,
    ) -> Option<Vec<(u64, &String, &Value)>> {
        let level = plane.channels.iter().any(|c| c == channel);
        let feeds = &plane.feeds;
        let at = Self::scope_text(plane, scope);
        let field = interface::scope_field();
        let named = |payload: &Value| {
            interface::named_in_scope(payload.get(&field), &plane.architecture, &at)
        };
        if let Some(replay) = &self.fixtures.replay {
            if !level && !replay.channels.contains(channel) {
                return None;
            }
            let domain = |e: &str| e.split('.').nth(1).map(str::to_string);
            return Some(
                replay
                    .events
                    .iter()
                    .filter(|e| level || domain(&e.event).as_deref() == Some(channel))
                    .filter(|e| feeds.is_empty() || feeds.contains(&e.event))
                    .filter(|e| {
                        named(&e.payload)
                            .unwrap_or_else(|| e.at.within(scope.part.as_deref(), scope.instance))
                    })
                    .map(|e| (e.seq, &e.event, &e.payload))
                    .collect(),
            );
        }
        let scripts: Vec<_> = self
            .fixtures
            .scripts
            .iter()
            .filter(|(name, _)| level || name == channel)
            .collect();
        if scripts.is_empty() {
            return None;
        }
        let first = self.first_held(channel);
        Some(
            scripts
                .into_iter()
                .flat_map(|(_, events)| events.iter())
                .filter(|(event, _)| feeds.is_empty() || feeds.contains(event))
                .zip(1u64..)
                .filter(|(_, cursor)| *cursor >= first)
                .filter(|((_, payload), _)| named(payload).unwrap_or(true))
                .map(|((event, payload), cursor)| (cursor, event, payload))
                .collect(),
        )
    }

    /// The cursor of the first event a channel, as served, still holds on fixtures (1 when the
    /// retention names it not, and on a replayed run, which holds every event).
    fn first_held(&self, channel: &str) -> u64 {
        match &self.fixtures.replay {
            Some(_) => 1,
            None => self.fixtures.retention.get(channel).copied().unwrap_or(1),
        }
    }

    fn stream(
        &self,
        plane: &Plane,
        r: &Request,
        scope: &Scope,
        channel: &str,
        out: &mut TcpStream,
    ) -> io::Result<()> {
        if let Some(feed) = &self.fixtures.feed
            && feed.has(channel)
        {
            return self.stream_feed(feed, r, scope, channel, out);
        }
        let Some(events) = self.events(plane, scope, channel) else {
            let (s, b) = error(
                404,
                "NoSuchChannel",
                format!("no channel {channel} in the control plane"),
            );
            return wire::write_json(out, s, &[], &b);
        };
        let header = r.header(&interface::cursor_header()).map(str::trim);
        let after = header.and_then(|v| v.parse::<u64>().ok());
        // The events before the first one held are gone; a reconnect that needs one is refused.
        if let (Some(c), Some(text)) = (after, header)
            && c + 1 < self.first_held(channel)
            && !self.faults.stream_expired
        {
            return wire::write_json(out, 410, &[], &interface::cursor_expired_body(text));
        }
        out.write_all(
            b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        )?;
        for (cursor, event, payload) in events {
            let skip = match after {
                Some(c) if self.faults.resend_on_resume => cursor < c,
                Some(c) => cursor <= c,
                None => false,
            };
            if skip {
                continue;
            }
            let id = cursor.to_string();
            out.write_all(wire::event_text(event, Some(&id), &payload.to_string()).as_bytes())?;
        }
        out.flush()?;
        while !self.stop.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(200));
            out.write_all(b": keep-alive\n\n")?;
            out.flush()?;
        }
        Ok(())
    }

    /// A stream of a run appended to while it is served: every event at the scope after the
    /// cursor, then each one as it is appended, then the end marker once the stream is ended,
    /// then keep-alives until the client leaves or the server stops.
    fn stream_feed(
        &self,
        feed: &Feed,
        r: &Request,
        scope: &Scope,
        channel: &str,
        out: &mut TcpStream,
    ) -> io::Result<()> {
        let after = r
            .header(&interface::cursor_header())
            .and_then(|v| v.trim().parse::<u64>().ok());
        out.write_all(
            b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        )?;
        out.flush()?;
        let _client = feed.connect();
        let (mut next, mut end_sent) = (0usize, false);
        while !self.stop.load(Ordering::SeqCst) {
            let (events, end) = feed.since(channel, next, end_sent, Duration::from_millis(200));
            if events.is_empty() && end.is_none() {
                out.write_all(b": keep-alive\n\n")?;
                out.flush()?;
                continue;
            }
            let mut text = String::new();
            next += events.len();
            for e in events {
                if after.is_some_and(|c| e.seq <= c)
                    || !e.at.within(scope.part.as_deref(), scope.instance)
                {
                    continue;
                }
                text.push_str(&wire::event_text(
                    &e.event,
                    Some(&e.seq.to_string()),
                    &e.data,
                ));
            }
            if let Some(data) = end {
                text.push_str(&wire::event_text(END_EVENT, None, &data));
                end_sent = true;
            }
            out.write_all(text.as_bytes())?;
            out.flush()?;
        }
        Ok(())
    }

    fn command(&self, plane: &Plane, r: &Request, scope: &Scope, command: &str) -> (u16, String) {
        let input: Map<String, Value> = match serde_json::from_slice(&r.body) {
            Ok(Value::Object(m)) => m,
            _ => return error(400, "InvalidRequest", "a command's input is a JSON object"),
        };
        if !plane.commands.contains(command) {
            return error(
                404,
                "NoSuchCommand",
                format!("{command} is no command of the control plane"),
            );
        }
        let found = self.fixtures.outcomes.iter().find(|o| {
            o.command == command
                && o.input
                    .as_ref()
                    .is_none_or(|want| want.iter().all(|(k, v)| input.get(k) == Some(v)))
        });
        let (status, row) = match found {
            Some(Outcome {
                refused: Some(row), ..
            }) => (422, row.clone()),
            Some(Outcome {
                accepted: Some(row),
                ..
            }) => (200, row.clone()),
            _ => (200, Value::Null),
        };
        if let Ok(mut list) = self.recorded.lock() {
            list.push(json!({
                "ingress": plane.ingress,
                "scope": Self::scope_text(plane, scope),
                "command": command,
                "input": input,
                "status": status,
            }));
        }
        (status, json!({ "row": row }).to_string())
    }

    fn actions(&self, plane: &Plane) -> (u16, String) {
        let list: Vec<Value> = plane
            .commands
            .iter()
            .map(|c| {
                if self.faults.withhold.as_deref() == Some(c.as_str()) {
                    json!({"command": c, "allowed": false})
                } else {
                    json!({"command": c, "allowed": true, "grant_id": GRANT})
                }
            })
            .collect();
        (200, Value::Array(list).to_string())
    }

    /// R6: the architecture of the plane; each part of the plane in scope (every part at the
    /// architecture, the part itself at a part or a copy) with its copies and the views, commands
    /// and feeds of the blocks of the ports the contract binds to it, each marked served as R1,
    /// R4 and R2 answer it here; the ingress with every operation; and the retention of each
    /// channel that no longer holds its first events. The server runs no revision of the
    /// architecture: `revision_id` is empty.
    fn describe(&self, plane: &Plane, scope: &Scope) -> (u16, String) {
        let fixtures = &self.fixtures;
        let serves_view = |v: &str| {
            plane.views.contains(v) && (fixtures.replay.is_some() || fixtures.views.contains_key(v))
        };
        let plays = |e: &str| {
            (plane.feeds.is_empty() || plane.feeds.contains(e))
                && match &fixtures.replay {
                    Some(r) => r.events.iter().any(|x| x.event == e),
                    None => fixtures
                        .scripts
                        .iter()
                        .any(|(_, s)| s.iter().any(|(x, _)| x == e)),
                }
        };
        let parts: Vec<Value> = plane
            .parts
            .iter()
            .filter(|p| scope.part.as_ref().is_none_or(|s| *s == p.path))
            .map(|p| {
                let [views, commands, events] = crate::source::port_surface(
                    plane
                        .ports
                        .iter()
                        .filter(|(_, part)| *part == p.path)
                        .map(|(port, _)| port.as_str()),
                );
                json!({
                    "path": p.path,
                    "instances": p.count,
                    "views": crate::source::marked(views, &serves_view),
                    "commands": crate::source::marked(commands, &|c| plane.commands.contains(c)),
                    "feeds": crate::source::marked(events, &plays),
                })
            })
            .collect();
        let channels: Vec<Value> = fixtures
            .retention
            .keys()
            .filter(|c| self.events(plane, scope, c).is_some())
            .filter_map(|c| crate::source::retention(c, self.first_held(c)))
            .collect();
        let operations: Vec<String> = interface::operations().into_iter().map(|o| o.id).collect();
        let mut out = json!({
            "architecture_id": plane.architecture,
            "name": plane.architecture,
            "revision_id": "",
            "parts": parts,
            "ingress": {"name": plane.ingress, "operations": operations},
        });
        if !channels.is_empty() {
            out["channels"] = Value::Array(channels);
        }
        (200, out.to_string())
    }
}
