//! The conformance suite of the runtime interface (`ui/runtime.openapi.yaml`), run against a
//! source by its root URL: the fixture source first, then any runtime's adapter. A plan
//! (`agenticspec-runtime-conformance/1`, the fixture source's is `ui/views/source/plan.json`)
//! names what the source holds: the architecture, the scopes and their views, a channel that
//! sends events, commands with the answer expected, and the principal's grants.
//!
//! The checks, each named by what it requested:
//!
//! - `unauthenticated R1|R2|R4|R5 …`: without credentials the answer is 401 with no row.
//! - `R1 <view> at <scope>`: every row is in scope of the placements to that scope, and no row
//!   of the architecture's read that is in scope is left out. A failure names the view and the
//!   row's key.
//! - `R3 <view> at <scope>`: the placement views answer `{"rows": [...]}`.
//! - `R2 resume …`: a reconnect with the cursor of event k gets exactly the events after it, in
//!   order, and none at or before it. `R2 scope …`: every event is in scope. `R2 expired …`: a
//!   reconnect from the cursor the plan names as expired is answered 410
//!   `{"error": "cursor_expired", "cursor": …}` and no event; skipped when the plan names none.
//! - `R4 <command> at <scope>`: an accepted command answers `{"row"}`, a refused one 422 with the
//!   refusal's row.
//! - `R5 at <scope>`: every allowed command names a grant of the principal that covers it, and
//!   no covered command is withheld. `R5 hidden <command> at <scope>`: a command R5 does not
//!   allow is refused by R4.
//! - `R6 at <scope>`: the description's parts are exactly those R3 `Parts` lists at the scope,
//!   every view, command and feed it lists is one of the port catalogue's, and a view it marks
//!   served does not answer `view_not_served` on R1; skipped when the source has no R6 (404).
//!
//! [`run_plane`] needs no plan: it checks a running server against the default control plane of
//! an architecture ([`crate::plane::Plane`]), the mode a runtime runs against itself. With no
//! plan to name an expired cursor, it takes the retention the source states in R6.
//!
//! In both modes a read the source answers with the declared "not served" answer (404
//! `{"error": "view_not_served", "view": …}` naming the view read) is a skipped check, any other
//! 404 a failed one; a row's `scope` field, when it holds a scope of the architecture, decides
//! its scope over the entity-id rule ([`interface::in_scope_at`]); and every write carries what a
//! page of the source's origin sends: `Origin` (the source's own, or [`Options::origin`]) and
//! [`Options::headers`].

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::time::{Duration, Instant};

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value, json};

use crate::interface;
use crate::source::Grant;
use crate::wire;

/// What the source holds, as the tester set it up.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub format: String,
    pub architecture_id: String,
    /// The bearer token; `AGENTICSPEC_UI_TOKEN` replaces it in `agenticspec ui conform`.
    #[serde(default)]
    pub token: Option<String>,
    pub scopes: Vec<ScopePlan>,
    #[serde(default)]
    pub feed: Option<FeedPlan>,
    #[serde(default)]
    pub commands: Vec<CommandPlan>,
    #[serde(default)]
    pub actions: Option<ActionsPlan>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopePlan {
    pub part: String,
    #[serde(default)]
    pub instance: Option<u32>,
    pub views: Vec<String>,
}

fn five() -> usize {
    5
}
fn three() -> usize {
    3
}
fn wait() -> u64 {
    5000
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeedPlan {
    #[serde(default)]
    pub part: Option<String>,
    #[serde(default)]
    pub instance: Option<u32>,
    pub channel: String,
    #[serde(default)]
    pub params: BTreeMap<String, String>,
    /// How many events the first connection waits for.
    #[serde(default = "five")]
    pub events: usize,
    /// The event whose cursor the reconnect names, counted from 1.
    #[serde(default = "three")]
    pub resume_after: usize,
    /// How long a connection waits for its events, in milliseconds.
    #[serde(default = "wait")]
    pub wait_ms: u64,
    /// A cursor of the channel the source no longer holds the events after: a reconnect with it
    /// is answered 410 `cursor_expired`. Without it `R2 expired` is skipped.
    #[serde(default)]
    pub expired: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Expect {
    Accepted,
    Refused,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommandPlan {
    #[serde(default)]
    pub part: Option<String>,
    #[serde(default)]
    pub instance: Option<u32>,
    pub command: String,
    pub input: Value,
    pub expect: Expect,
    /// The error a refusal names.
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionsPlan {
    pub principal_id: String,
    /// The action class of each command (standing in for the core action class catalog).
    pub action_classes: BTreeMap<String, String>,
    pub grants: Vec<Grant>,
    /// An input per command, posted through R4 where R5 does not allow the command.
    #[serde(default)]
    pub probes: BTreeMap<String, Value>,
}

impl Plan {
    pub fn parse(text: &str) -> Result<Plan, String> {
        let plan: Plan = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if plan.format != "agenticspec-runtime-conformance/1" {
            return Err(format!(
                "format {} is not agenticspec-runtime-conformance/1",
                plan.format
            ));
        }
        Ok(plan)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Passed,
    Failed,
    Skipped,
}

impl Status {
    pub fn word(self) -> &'static str {
        match self {
            Status::Passed => "passed",
            Status::Failed => "failed",
            Status::Skipped => "skipped",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Check {
    pub name: String,
    pub status: Status,
    pub detail: String,
}

impl fmt::Display for Check {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}: {}", self.status.word(), self.name, self.detail)
    }
}

#[derive(Debug, Clone)]
pub struct Report {
    pub source: String,
    pub checks: Vec<Check>,
}

impl Report {
    pub fn count(&self, s: Status) -> usize {
        self.checks.iter().filter(|c| c.status == s).count()
    }

    pub fn failed(&self) -> Vec<&Check> {
        self.checks
            .iter()
            .filter(|c| c.status == Status::Failed)
            .collect()
    }

    /// The checks whose name starts with `prefix`.
    pub fn named(&self, prefix: &str) -> Vec<&Check> {
        self.checks
            .iter()
            .filter(|c| c.name.starts_with(prefix))
            .collect()
    }

    /// Every check on one line, `passed|failed|skipped <name>: <detail>`, in the order run; a
    /// line break inside a detail becomes a space.
    pub fn lines(&self) -> Vec<String> {
        self.checks
            .iter()
            .map(|c| {
                c.to_string()
                    .split(['\r', '\n'])
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect()
    }

    pub fn to_json(&self) -> Value {
        json!({
            "source": self.source,
            "passed": self.count(Status::Passed),
            "failed": self.count(Status::Failed),
            "skipped": self.count(Status::Skipped),
            "checks": self.checks.iter().map(|c| json!({
                "name": c.name, "status": c.status.word(), "detail": c.detail
            })).collect::<Vec<_>>(),
        })
    }
}

/// How long the suite waits, and what it sends on a write beside the credentials.
#[derive(Debug, Clone)]
pub struct Options {
    /// For one request or connection.
    pub timeout: Duration,
    /// With no event after a reconnect's last expected one, before it is judged.
    pub idle: Duration,
    /// The `Origin` of every write (R4); the source's own origin ([`origin_of`]) when absent.
    pub origin: Option<String>,
    /// Headers sent on every write beside `Origin`, such as a CSRF token.
    pub headers: Vec<(String, String)>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            timeout: Duration::from_secs(5),
            idle: Duration::from_millis(300),
            origin: None,
            headers: Vec::new(),
        }
    }
}

/// The origin of a source's root, what a page served from it sends as `Origin`:
/// `http://host[:port]`, the port left out when it is 80.
///
/// # Errors
///
/// The root is no `http://` address.
pub fn origin_of(root: &str) -> Result<String, String> {
    let url = wire::Url::parse(root)?;
    let host = url.host.to_ascii_lowercase();
    Ok(if url.port == 80 {
        format!("http://{host}")
    } else {
        format!("http://{host}:{}", url.port)
    })
}

/// The value of `--origin`: `scheme://host[:port]`, a trailing `/` left out.
///
/// # Errors
///
/// No scheme, no host, a path, or a character a header value cannot hold.
pub fn parse_origin(text: &str) -> Result<String, String> {
    let origin = text.strip_suffix('/').unwrap_or(text);
    let ok = origin.split_once("://").is_some_and(|(scheme, host)| {
        !scheme.is_empty()
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
            && !host.is_empty()
            && !host.contains(['/', '?', '#'])
    }) && !origin.chars().any(|c| c.is_whitespace() || c.is_control());
    if ok {
        Ok(origin.to_string())
    } else {
        Err(format!(
            "{text:?} is no origin; name one as scheme://host[:port], such as http://127.0.0.1:7430"
        ))
    }
}

/// A `--header 'Name: value'`, sent on every write: the name a token, the value without line
/// breaks. `Origin` is named with `--origin`; `Host`, `Content-Length`, `Content-Type` and
/// `Authorization` are the suite's own.
///
/// # Errors
///
/// No `:`, an empty or invalid name, a line break, or a header the suite sets itself.
pub fn parse_header(text: &str) -> Result<(String, String), String> {
    let Some((name, value)) = text.split_once(':') else {
        return Err(format!("{text:?} is no header; write it as 'Name: value'"));
    };
    let (name, value) = (name.trim(), value.trim());
    let token = |c: char| c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c);
    if name.is_empty() || !name.chars().all(token) {
        return Err(format!("{text:?}: {name:?} is no header name"));
    }
    if value.chars().any(|c| c.is_control() && c != '\t') {
        return Err(format!("{text:?}: the value holds a control character"));
    }
    if name.eq_ignore_ascii_case("origin") {
        return Err(format!("{text:?}: name the origin with --origin"));
    }
    for own in ["host", "content-length", "content-type", "authorization"] {
        if name.eq_ignore_ascii_case(own) {
            return Err(format!(
                "{text:?}: the suite sets {name} itself (the token is AGENTICSPEC_UI_TOKEN)"
            ));
        }
    }
    Ok((name.to_string(), value.to_string()))
}

/// What every write carries beside the credentials: `Origin` (the option's, else the root's)
/// and the option's headers.
fn write_headers(root: &str, options: &Options) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(origin) = options.origin.clone().or_else(|| origin_of(root).ok()) {
        out.push(("Origin".to_string(), origin));
    }
    out.extend(options.headers.iter().cloned());
    out
}

/// Why a read gave no rows: the source does not serve the view (404 `view_not_served`, a
/// skipped check), or anything else (a failed one).
enum Unread {
    NotServed(String),
    Failed(String),
}

impl Unread {
    fn judged(self) -> (Status, String) {
        match self {
            Unread::NotServed(view) => (
                Status::Skipped,
                format!("the source does not serve {view} (404 view_not_served)"),
            ),
            Unread::Failed(e) => (Status::Failed, e),
        }
    }
}

/// A row of a read with the name of its first field, the view's key.
struct Row {
    first: Option<String>,
    map: Map<String, Value>,
}

impl<'de> Deserialize<'de> for Row {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Row, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Row;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a row object")
            }
            fn visit_map<M: MapAccess<'de>>(self, mut m: M) -> Result<Row, M::Error> {
                let mut row = Row {
                    first: None,
                    map: Map::new(),
                };
                while let Some((k, v)) = m.next_entry::<String, Value>()? {
                    if row.first.is_none() {
                        row.first = Some(k.clone());
                    }
                    row.map.insert(k, v);
                }
                Ok(row)
            }
        }
        d.deserialize_map(V)
    }
}

impl Row {
    /// `field=value` of the key.
    fn key(&self) -> String {
        match &self.first {
            Some(k) => format!("{k}={}", text(&self.map[k])),
            None => "an empty row".into(),
        }
    }

    fn key_value(&self) -> String {
        self.first
            .as_ref()
            .map(|k| text(&self.map[k]))
            .unwrap_or_default()
    }
}

fn text(v: &Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), String::from)
}

#[derive(Deserialize)]
struct Rows {
    rows: Vec<Row>,
}

struct Suite<'a> {
    root: &'a str,
    plan: &'a Plan,
    token: Option<&'a str>,
    options: Options,
    /// `Origin` and the option's headers, sent on every write.
    writes: Vec<(String, String)>,
    checks: Vec<Check>,
}

fn query(params: &BTreeMap<String, String>) -> String {
    if params.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = params
        .iter()
        .map(|(k, v)| format!("{}={}", wire::percent_encode(k), wire::percent_encode(v)))
        .collect();
    format!("?{}", parts.join("&"))
}

impl Suite<'_> {
    fn push(&mut self, name: String, status: Status, detail: impl Into<String>) {
        self.checks.push(Check {
            name,
            status,
            detail: detail.into(),
        });
    }

    fn url(&self, part: Option<&str>, instance: Option<u32>) -> String {
        interface::scope_url(self.root, &self.plan.architecture_id, part, instance)
    }

    fn scope_name(&self, part: Option<&str>, instance: Option<u32>) -> String {
        interface::scope_path(&self.plan.architecture_id, part, instance)
    }

    fn auth(&self) -> Option<String> {
        self.token.map(|t| format!("Bearer {t}"))
    }

    fn get(&self, url: &str, authed: bool) -> Result<wire::Response, String> {
        let auth = self.auth();
        let headers: Vec<(&str, &str)> = match (&auth, authed) {
            (Some(a), true) => vec![("Authorization", a.as_str())],
            _ => vec![],
        };
        wire::request("GET", url, &headers, None, self.options.timeout)
            .map_err(|e| format!("GET {url}: {e}"))
    }

    fn post(&self, url: &str, body: &Value, authed: bool) -> Result<wire::Response, String> {
        let auth = self.auth();
        let mut headers: Vec<(&str, &str)> = vec![("Content-Type", "application/json")];
        if let (Some(a), true) = (&auth, authed) {
            headers.push(("Authorization", a.as_str()));
        }
        headers.extend(self.writes.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        let text = body.to_string();
        wire::request(
            "POST",
            url,
            &headers,
            Some(text.as_bytes()),
            self.options.timeout,
        )
        .map_err(|e| format!("POST {url}: {e}"))
    }

    /// `{"rows": [...]}` of a view at a scope.
    fn rows(
        &self,
        view: &str,
        part: Option<&str>,
        instance: Option<u32>,
    ) -> Result<Vec<Row>, Unread> {
        let url = format!("{}/api/views/{view}", self.url(part, instance));
        let r = self.get(&url, true).map_err(Unread::Failed)?;
        if r.status == 404 && interface::is_view_not_served(&r.body, view) {
            return Err(Unread::NotServed(view.to_string()));
        }
        if r.status != 200 {
            return Err(Unread::Failed(format!(
                "GET {url} answered {}: {}",
                r.status,
                r.text()
            )));
        }
        serde_json::from_slice::<Rows>(&r.body)
            .map(|b| b.rows)
            .map_err(|e| Unread::Failed(format!("GET {url} is not {{\"rows\": [...]}}: {e}")))
    }

    /// The entity ids placed to a scope, read from `Placements` at the architecture.
    fn placed(
        &self,
        part: Option<&str>,
        instance: Option<u32>,
    ) -> Result<BTreeSet<String>, Unread> {
        let rows = self.rows("agentic.architecture.Placements", None, None)?;
        Ok(rows
            .iter()
            .filter(|r| {
                part.is_none_or(|p| r.map.get("part_path").and_then(Value::as_str) == Some(p))
                    && instance.is_none_or(|i| {
                        r.map.get("instance").and_then(Value::as_u64) == Some(u64::from(i))
                    })
            })
            .filter_map(|r| {
                r.map
                    .get("entity_id")
                    .and_then(Value::as_str)
                    .map(String::from)
            })
            .collect())
    }

    fn unauthenticated(&mut self) {
        let Some(first) = self.plan.scopes.first() else {
            return;
        };
        let (part, instance) = (Some(first.part.as_str()), first.instance);
        let scope = self.scope_name(part, instance);
        let base = self.url(part, instance);
        let judge = |r: Result<wire::Response, String>| -> (Status, String) {
            match r {
                Err(e) => (Status::Failed, e),
                Ok(r) if r.status != 401 => (
                    Status::Failed,
                    format!("answered {} without credentials, not 401", r.status),
                ),
                Ok(r) => {
                    let body: Value = serde_json::from_slice(&r.body).unwrap_or(Value::Null);
                    if body.get("rows").is_some() || body.get("row").is_some() {
                        (Status::Failed, "answered 401 with a row".into())
                    } else {
                        (Status::Passed, "401, no row".into())
                    }
                }
            }
        };
        let view = first
            .views
            .first()
            .cloned()
            .unwrap_or_else(|| "agentic.architecture.Parts".into());
        let (s, d) = judge(self.get(&format!("{base}/api/views/{view}"), false));
        self.push(format!("unauthenticated R1 {view} at {scope}"), s, d);
        if let Some(feed) = &self.plan.feed {
            let url = format!("{base}/api/channels/{}", feed.channel);
            let (s, d) = match wire::subscribe(&url, &[], self.options.timeout) {
                Err(e) => (Status::Failed, format!("GET {url}: {e}")),
                Ok(st) => {
                    let got = st.next(Duration::from_millis(100));
                    if st.status != 401 {
                        (
                            Status::Failed,
                            format!("answered {} without credentials, not 401", st.status),
                        )
                    } else if got.is_some() {
                        (
                            Status::Failed,
                            "streamed an event without credentials".into(),
                        )
                    } else {
                        (Status::Passed, "401, no event".into())
                    }
                }
            };
            self.push(
                format!("unauthenticated R2 {} at {scope}", feed.channel),
                s,
                d,
            );
        }
        if let Some(c) = self.plan.commands.first() {
            let url = format!("{base}/api/commands/{}", c.command);
            let (s, d) = judge(self.post(&url, &c.input, false));
            self.push(format!("unauthenticated R4 {} at {scope}", c.command), s, d);
        }
        if self.plan.actions.is_some() {
            let (s, d) = judge(self.get(&format!("{base}/api/actions"), false));
            self.push(format!("unauthenticated R5 at {scope}"), s, d);
        }
    }

    fn scoped_reads(&mut self) {
        let arch = self.plan.architecture_id.clone();
        let all = match self.placed(None, None) {
            Ok(p) => p,
            Err(e) => {
                let (s, d) = e.judged();
                self.push(format!("R1 placements at {arch}"), s, d);
                return;
            }
        };
        let mut seen_arch = BTreeSet::new();
        for sp in self.plan.scopes.clone() {
            let (part, instance) = (Some(sp.part.as_str()), sp.instance);
            let scope = self.scope_name(part, instance);
            let placed = match self.placed(part, instance) {
                Ok(p) => p,
                Err(e) => {
                    let (s, d) = e.judged();
                    self.push(format!("R1 placements at {scope}"), s, d);
                    continue;
                }
            };
            let in_scope = |r: &Row, placed: &BTreeSet<String>, at: &str| {
                interface::in_scope_at(&r.map, placed, &arch, at)
            };
            for view in &sp.views {
                let arch_rows = self.rows(view, None, None);
                if seen_arch.insert(view.clone()) {
                    let name = format!("R1 {view} at {arch}");
                    match &arch_rows {
                        Err(Unread::NotServed(v)) => {
                            let (s, d) = Unread::NotServed(v.clone()).judged();
                            self.push(name, s, d);
                        }
                        Err(Unread::Failed(e)) => self.push(name, Status::Failed, e.clone()),
                        Ok(rows) => match rows.iter().find(|r| !in_scope(r, &all, &arch)) {
                            Some(r) => self.push(
                                name,
                                Status::Failed,
                                format!(
                                    "{view} returned the row {}, which no placement in {arch} reaches",
                                    r.key()
                                ),
                            ),
                            None => self.push(name, Status::Passed, format!("{} in scope", count(rows.len(), "row"))),
                        },
                    }
                }
                let name = format!("R1 {view} at {scope}");
                let rows = match self.rows(view, part, instance) {
                    Ok(r) => r,
                    Err(e) => {
                        let (s, d) = e.judged();
                        self.push(name, s, d);
                        continue;
                    }
                };
                let field = interface::scope_field();
                let named =
                    |r: &Row| interface::named_scope(r.map.get(&field), &arch).map(String::from);
                if let Some(r) = rows.iter().find(|r| !in_scope(r, &placed, &scope)) {
                    let why = match named(r) {
                        Some(n) => format!(" of scope {n}, which is not in scope at {scope}"),
                        None => format!(", which no placement to {scope} reaches"),
                    };
                    self.push(
                        name,
                        Status::Failed,
                        format!("{view} returned the row {}{why}", r.key()),
                    );
                    continue;
                }
                if let Ok(arch_rows) = &arch_rows {
                    let got: BTreeSet<String> = rows.iter().map(Row::key_value).collect();
                    if let Some(r) = arch_rows
                        .iter()
                        .filter(|r| in_scope(r, &placed, &scope))
                        .find(|r| !got.contains(&r.key_value()))
                    {
                        let why = match named(r) {
                            Some(n) => format!(" of scope {n}, which is in scope at {scope}"),
                            None => format!(", which a placement to {scope} reaches"),
                        };
                        self.push(
                            name,
                            Status::Failed,
                            format!("{view} left out the row {}{why}", r.key()),
                        );
                        continue;
                    }
                }
                self.push(
                    name,
                    Status::Passed,
                    format!("{}, each in scope", count(rows.len(), "row")),
                );
            }
        }
    }

    fn placement_views(&mut self) {
        let mut scopes: Vec<(Option<String>, Option<u32>)> = vec![(None, None)];
        scopes.extend(
            self.plan
                .scopes
                .iter()
                .map(|s| (Some(s.part.clone()), s.instance)),
        );
        for (part, instance) in scopes {
            let scope = self.scope_name(part.as_deref(), instance);
            for view in interface::r3_views() {
                let name = format!("R3 {view} at {scope}");
                match self.rows(&view, part.as_deref(), instance) {
                    Ok(rows) => self.push(name, Status::Passed, count(rows.len(), "row")),
                    Err(e) => {
                        let (s, d) = e.judged();
                        self.push(name, s, d);
                    }
                }
            }
        }
    }

    fn collect(&self, stream: &wire::EventStream, n: usize, deadline: Instant) -> Vec<wire::Event> {
        let mut got = Vec::new();
        while got.len() < n {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            match stream.next(deadline - now) {
                Some(e) => got.push(e),
                None => break,
            }
        }
        got
    }

    fn feed(&mut self) {
        let Some(feed) = self.plan.feed.clone() else {
            return;
        };
        let (part, instance) = (feed.part.as_deref(), feed.instance);
        let scope = self.scope_name(part, instance);
        let name = format!("R2 resume {} at {scope}", feed.channel);
        let url = format!(
            "{}/api/channels/{}{}",
            self.url(part, instance),
            feed.channel,
            query(&feed.params)
        );
        let auth = self.auth();
        let mut headers: Vec<(&str, &str)> = Vec::new();
        if let Some(a) = &auth {
            headers.push(("Authorization", a.as_str()));
        }
        let wait = Duration::from_millis(feed.wait_ms);
        let first = match wire::subscribe(&url, &headers, self.options.timeout) {
            Err(e) => return self.push(name, Status::Failed, format!("GET {url}: {e}")),
            Ok(s) if s.status != 200 => {
                let d = format!(
                    "GET {url} answered {}: {}",
                    s.status,
                    String::from_utf8_lossy(&s.body)
                );
                return self.push(name, Status::Failed, d);
            }
            Ok(s) => {
                let got = self.collect(&s, feed.events, Instant::now() + wait);
                drop(s);
                got
            }
        };
        let k = feed.resume_after;
        if first.len() <= k || k == 0 {
            let d = format!(
                "the channel sent {} events within {} ms; the check needs more than {k}",
                first.len(),
                feed.wait_ms
            );
            return self.push(name, Status::Failed, d);
        }
        for (i, e) in first.iter().enumerate() {
            let bad = if e.id.as_deref().is_none_or(str::is_empty) {
                Some("has no id:")
            } else if !e.event.contains('.') {
                Some("is not named by a qualified event name")
            } else if serde_json::from_str::<Value>(&e.data).is_err() {
                Some("carries data that is not JSON")
            } else {
                None
            };
            if let Some(why) = bad {
                return self.push(
                    name,
                    Status::Failed,
                    format!("event {} ({}) {why}", i + 1, e.event),
                );
            }
        }
        if let Some(part) = part {
            let sname = format!("R2 scope {} at {scope}", feed.channel);
            match self.placed(Some(part), instance) {
                Err(e) => {
                    let (s, d) = e.judged();
                    self.push(sname, s, d);
                }
                Ok(placed) => {
                    let arch = &self.plan.architecture_id;
                    let out = first.iter().enumerate().find(|(_, e)| {
                        serde_json::from_str::<Value>(&e.data)
                            .ok()
                            .and_then(|v| v.as_object().cloned())
                            .is_none_or(|o| !interface::in_scope_at(&o, &placed, arch, &scope))
                    });
                    match out {
                        Some((i, e)) => self.push(
                            sname,
                            Status::Failed,
                            format!(
                                "event {} ({}, id {}) is out of scope",
                                i + 1,
                                e.event,
                                e.id.clone().unwrap_or_default()
                            ),
                        ),
                        None => self.push(
                            sname,
                            Status::Passed,
                            format!("{}, each in scope", count(first.len(), "event")),
                        ),
                    }
                }
            }
        }
        let cursor = first[k - 1].id.clone().unwrap_or_default();
        let header = interface::cursor_header();
        let mut again_headers = headers.clone();
        again_headers.push((header.as_str(), cursor.as_str()));
        let want = &first[k..];
        let again = match wire::subscribe(&url, &again_headers, self.options.timeout) {
            Err(e) => return self.push(name, Status::Failed, format!("GET {url}: {e}")),
            Ok(s) if s.status != 200 => {
                let d = format!(
                    "a reconnect answered {}: {}",
                    s.status,
                    String::from_utf8_lossy(&s.body)
                );
                return self.push(name, Status::Failed, d);
            }
            Ok(s) => {
                let mut got = self.collect(&s, want.len(), Instant::now() + wait);
                // Anything that follows at once is judged too: a resent event comes first.
                while let Some(e) = s.next(self.options.idle) {
                    got.push(e);
                    if got.len() > want.len() + 8 {
                        break;
                    }
                }
                got
            }
        };
        match judge_resume(&first, k, &again) {
            Ok(d) => self.push(name, Status::Passed, d),
            Err(d) => self.push(name, Status::Failed, d),
        }
    }

    /// `R2 expired <channel> at <scope>`: a reconnect from the plan's expired cursor is answered
    /// 410 `{"error": "cursor_expired", "cursor": c}` and no event; skipped when the plan names
    /// no expired cursor.
    fn feed_expired(&mut self) {
        let Some(feed) = self.plan.feed.clone() else {
            return;
        };
        let (part, instance) = (feed.part.as_deref(), feed.instance);
        let scope = self.scope_name(part, instance);
        let name = format!("R2 expired {} at {scope}", feed.channel);
        let Some(cursor) = feed.expired.clone() else {
            return self.push(
                name,
                Status::Skipped,
                "the plan names no cursor the channel no longer holds",
            );
        };
        let url = format!(
            "{}/api/channels/{}{}",
            self.url(part, instance),
            feed.channel,
            query(&feed.params)
        );
        let auth = self.auth();
        let header = interface::cursor_header();
        let mut headers: Vec<(&str, &str)> = vec![(header.as_str(), cursor.as_str())];
        if let Some(a) = &auth {
            headers.push(("Authorization", a.as_str()));
        }
        let (status, detail) = judge_expired(
            wire::subscribe(&url, &headers, self.options.timeout),
            &url,
            &feed.channel,
            &cursor,
            Duration::from_millis(feed.wait_ms),
        );
        self.push(name, status, detail);
    }

    fn commands(&mut self) {
        for c in self.plan.commands.clone() {
            let (part, instance) = (c.part.as_deref(), c.instance);
            let scope = self.scope_name(part, instance);
            let name = format!("R4 {} at {scope}", c.command);
            let url = format!("{}/api/commands/{}", self.url(part, instance), c.command);
            let r = match self.post(&url, &c.input, true) {
                Ok(r) => r,
                Err(e) => {
                    self.push(name, Status::Failed, e);
                    continue;
                }
            };
            let body: Value = serde_json::from_slice(&r.body).unwrap_or(Value::Null);
            let (s, d) = match c.expect {
                Expect::Accepted => match (r.status, body.get("row")) {
                    (200, Some(Value::Object(_) | Value::Null)) => {
                        (Status::Passed, "200 {\"row\"}".to_string())
                    }
                    (200, _) => (
                        Status::Failed,
                        format!("200 without {{\"row\"}}: {}", r.text()),
                    ),
                    (s, _) => (
                        Status::Failed,
                        format!("answered {s}, not 200: {}", r.text()),
                    ),
                },
                Expect::Refused => refusal(&r, &body, c.error.as_deref()),
            };
            self.push(name, s, d);
        }
    }

    fn actions(&mut self) {
        let Some(ap) = self.plan.actions.clone() else {
            return;
        };
        for sp in self.plan.scopes.clone() {
            let (part, instance) = (Some(sp.part.as_str()), sp.instance);
            let scope = self.scope_name(part, instance);
            let name = format!("R5 at {scope}");
            let url = format!("{}/api/actions", self.url(part, instance));
            let r = match self.get(&url, true) {
                Ok(r) => r,
                Err(e) => {
                    self.push(name, Status::Failed, e);
                    continue;
                }
            };
            if r.status == 404 {
                self.push(name, Status::Skipped, "the source has no R5 (404)");
                continue;
            }
            if r.status != 200 {
                self.push(
                    name,
                    Status::Failed,
                    format!("answered {}: {}", r.status, r.text()),
                );
                continue;
            }
            let list = match parse_actions(&r.body) {
                Ok(l) => l,
                Err(e) => {
                    self.push(name, Status::Failed, e);
                    continue;
                }
            };
            let covering = |cmd: &str| -> Vec<&Grant> {
                let class = ap.action_classes.get(cmd);
                let all: Vec<&Grant> = ap
                    .grants
                    .iter()
                    .filter(|g| {
                        g.grantee_id == ap.principal_id
                            && g.state == "Active"
                            && Some(&g.action_class) == class
                            && interface::covers(&g.scope, &scope)
                    })
                    .collect();
                if all.iter().any(|g| g.effect == "Deny") {
                    return Vec::new();
                }
                all.into_iter()
                    .filter(|g| g.effect == "Allow" || g.effect == "ApprovalRequired")
                    .collect()
            };
            // The faults by weight: an allowance no grant covers, a wrong grant, a withheld one.
            let mut faults: [Option<String>; 3] = [None, None, None];
            for (cmd, allowed, grant) in &list {
                if !ap.action_classes.contains_key(cmd) {
                    continue;
                }
                let cov = covering(cmd);
                let (i, d) = if *allowed && cov.is_empty() {
                    (
                        0,
                        format!(
                            "R5 allows {cmd} at {scope}, which no grant of the principal covers"
                        ),
                    )
                } else if *allowed && !cov.iter().any(|g| Some(&g.grant_id) == grant.as_ref()) {
                    let g = grant.clone().unwrap_or_else(|| "(none named)".into());
                    (
                        1,
                        format!("R5 allows {cmd} at {scope} by grant {g}, which does not cover it"),
                    )
                } else if !*allowed && !cov.is_empty() {
                    (
                        2,
                        format!(
                            "R5 withholds {cmd} at {scope}, which grant {} covers",
                            cov[0].grant_id
                        ),
                    )
                } else {
                    continue;
                };
                faults[i].get_or_insert(d);
            }
            let mut fault = faults.into_iter().flatten().next();
            if fault.is_none() {
                for cmd in ap.action_classes.keys() {
                    if !list.iter().any(|(c, _, _)| c == cmd) && !covering(cmd).is_empty() {
                        fault = Some(format!(
                            "R5 does not list {cmd} at {scope}, which a grant of the principal covers"
                        ));
                        break;
                    }
                }
            }
            match fault {
                Some(d) => self.push(name, Status::Failed, d),
                None => {
                    let n = list.iter().filter(|(_, a, _)| *a).count();
                    self.push(
                        name,
                        Status::Passed,
                        format!(
                            "{n} of {} commands allowed, each by a grant that covers it",
                            list.len()
                        ),
                    );
                }
            }
            for (cmd, input) in &ap.probes {
                let allowed = list.iter().any(|(c, a, _)| c == cmd && *a);
                if allowed {
                    continue;
                }
                let hname = format!("R5 hidden {cmd} at {scope}");
                let url = format!("{}/api/commands/{cmd}", self.url(part, instance));
                match self.post(&url, input, true) {
                    Err(e) => self.push(hname, Status::Failed, e),
                    Ok(r) => {
                        let body: Value = serde_json::from_slice(&r.body).unwrap_or(Value::Null);
                        let (s, d) = refusal(&r, &body, None);
                        self.push(hname, s, d);
                    }
                }
            }
        }
    }
}

/// How a reconnect to `channel` from the `cursor` it no longer holds is judged: 410
/// `{"error": "cursor_expired", "cursor": cursor}` and no event passes; a stream (with the event
/// it sent within `wait`), another body or another status fails.
fn judge_expired(
    r: std::io::Result<wire::EventStream>,
    url: &str,
    channel: &str,
    cursor: &str,
    wait: Duration,
) -> (Status, String) {
    match r {
        Err(e) => (Status::Failed, format!("GET {url}: {e}")),
        Ok(s) if s.status == 410 && interface::is_cursor_expired(&s.body, cursor) => (
            Status::Passed,
            format!("410 cursor_expired for cursor {cursor} of {channel}, no event"),
        ),
        Ok(s) if s.status == 410 => (
            Status::Failed,
            format!(
                "a reconnect to {channel} from the expired cursor {cursor} answered 410 without {}: {}",
                interface::cursor_expired_body(cursor),
                String::from_utf8_lossy(&s.body)
            ),
        ),
        Ok(s) if s.status == 200 => {
            let what = s.next(wait).map_or_else(
                || "a stream".to_string(),
                |e| format!("the event {} (id {})", e.event, e.id.unwrap_or_default()),
            );
            (
                Status::Failed,
                format!(
                    "a reconnect to {channel} from the expired cursor {cursor} was streamed {what}, not 410 cursor_expired"
                ),
            )
        }
        Ok(s) => (
            Status::Failed,
            format!(
                "a reconnect to {channel} from the expired cursor {cursor} answered {}, not 410 cursor_expired: {}",
                s.status,
                String::from_utf8_lossy(&s.body)
            ),
        ),
    }
}

/// The lists `views`, `commands` and `feeds` of each part of an R6 description at `scope`: each
/// entry `{name, served}` and one of the port catalogue's (`known`, in that order). `Ok` holds the
/// views marked served.
fn judge_surface(
    parts: &[Value],
    scope: &str,
    known: [&BTreeSet<String>; 3],
) -> Result<BTreeSet<String>, String> {
    let mut served = BTreeSet::new();
    for p in parts {
        let path = p["path"].as_str().unwrap_or_default();
        for ((key, kind), names) in [
            ("views", "view"),
            ("commands", "command"),
            ("feeds", "event"),
        ]
        .into_iter()
        .zip(known)
        {
            let Some(list) = p[key].as_array() else {
                return Err(format!(
                    "R6 at {scope}: the part {path} holds no list {key}"
                ));
            };
            for e in list {
                let (Some(n), Some(s)) = (e["name"].as_str(), e["served"].as_bool()) else {
                    return Err(format!(
                        "R6 at {scope}: the part {path} holds an entry of {key} without name and served: {e}"
                    ));
                };
                if !names.contains(n) {
                    return Err(format!(
                        "R6 at {scope} lists the {kind} {n} of the part {path}, which is no {kind} of the port catalogue"
                    ));
                }
                if s && key == "views" {
                    served.insert(n.to_string());
                }
            }
        }
    }
    Ok(served)
}

/// The retention an R6 description states, `channels`: each `(name, retained_from, expired)`;
/// none when it states none.
fn judge_channels(d: &Value, scope: &str) -> Result<Vec<(String, String, String)>, String> {
    let Some(v) = d.get("channels") else {
        return Ok(Vec::new());
    };
    let list = v
        .as_array()
        .ok_or_else(|| format!("R6 at {scope}: channels is no list: {v}"))?;
    list.iter()
        .map(|c| {
            match (
                c["name"].as_str(),
                c["retained_from"].as_str(),
                c["expired"].as_str(),
            ) {
                (Some(n), Some(r), Some(e)) => Ok((n.to_string(), r.to_string(), e.to_string())),
                _ => Err(format!(
                    "R6 at {scope}: a channel without name, retained_from and expired: {c}"
                )),
            }
        })
        .collect()
}

/// Every view, command and event of the port catalogue built into the binary, the names an R6
/// description may list.
fn catalogue() -> [BTreeSet<String>; 3] {
    let mut out: [BTreeSet<String>; 3] = Default::default();
    let Ok(ports) = crate::operator::built_in_ports() else {
        return out;
    };
    for d in ports["domains"]
        .as_object()
        .into_iter()
        .flat_map(|m| m.values())
    {
        for (i, key) in ["views", "commands", "events"].iter().enumerate() {
            match &d[key] {
                Value::Array(a) => {
                    out[i].extend(a.iter().filter_map(|v| v.as_str().map(String::from)))
                }
                Value::Object(m) => out[i].extend(m.keys().cloned()),
                _ => {}
            }
        }
    }
    out
}

impl Suite<'_> {
    /// `R6 at <scope>` at the architecture and at each scope of the plan: the description names
    /// the plan's architecture, its parts are exactly those R3 `Parts` lists at the scope, every
    /// view, command and feed it lists is one of the port catalogue's, and no view it marks
    /// served answers `view_not_served` on R1. A source without R6 (404) skips it.
    fn describe(&mut self) {
        let [views, commands, events] = catalogue();
        let mut scopes: Vec<(Option<String>, Option<u32>)> = vec![(None, None)];
        scopes.extend(
            self.plan
                .scopes
                .iter()
                .map(|s| (Some(s.part.clone()), s.instance)),
        );
        for (part, instance) in scopes {
            let part = part.as_deref();
            let scope = self.scope_name(part, instance);
            let name = format!("R6 at {scope}");
            let url = format!("{}/api/describe", self.url(part, instance));
            let r = match self.get(&url, true) {
                Ok(r) => r,
                Err(e) => {
                    self.push(name, Status::Failed, e);
                    continue;
                }
            };
            if r.status == 404 {
                self.push(name, Status::Skipped, "the source has no R6 (404)");
                continue;
            }
            if r.status != 200 {
                let d = format!("answered {}: {}", r.status, r.text());
                self.push(name, Status::Failed, d);
                continue;
            }
            let judged = serde_json::from_slice::<Value>(&r.body)
                .map_err(|e| format!("R6 is not JSON: {e}"))
                .and_then(|d| {
                    self.judge_description(&d, part, instance, &scope, [&views, &commands, &events])
                });
            match judged {
                Ok(d) => self.push(name, Status::Passed, d),
                Err(d) => self.push(name, Status::Failed, d),
            }
        }
    }

    fn judge_description(
        &self,
        d: &Value,
        part: Option<&str>,
        instance: Option<u32>,
        scope: &str,
        known: [&BTreeSet<String>; 3],
    ) -> Result<String, String> {
        let arch = &self.plan.architecture_id;
        if d["architecture_id"].as_str() != Some(arch) {
            return Err(format!(
                "R6 at {scope} names the architecture {}, not {arch}",
                d["architecture_id"]
            ));
        }
        let parts = d["parts"]
            .as_array()
            .ok_or_else(|| format!("R6 at {scope} holds no list parts"))?;
        let described: Vec<&str> = parts.iter().filter_map(|p| p["path"].as_str()).collect();
        if described.len() != parts.len() {
            return Err(format!("R6 at {scope} holds a part without a path"));
        }
        let listed = self
            .rows("agentic.architecture.Parts", part, instance)
            .map(|rows| {
                rows.iter()
                    .filter_map(|r| r.map.get("name").and_then(Value::as_str).map(String::from))
                    .collect::<BTreeSet<String>>()
            });
        let compared = match &listed {
            Ok(listed) => {
                if let Some(p) = listed.iter().find(|p| !described.contains(&p.as_str())) {
                    return Err(format!(
                        "R6 at {scope} leaves out the part {p}, which R3 Parts lists there"
                    ));
                }
                if let Some(p) = described.iter().find(|p| !listed.contains(**p)) {
                    return Err(format!(
                        "R6 at {scope} lists the part {p}, which R3 Parts does not list there"
                    ));
                }
                "the parts R3 Parts lists"
            }
            Err(_) => "parts not compared, R3 Parts unread",
        };
        let served = judge_surface(parts, scope, known)?;
        judge_channels(d, scope)?;
        for view in &served {
            if let Err(Unread::NotServed(_)) = self.rows(view, part, instance) {
                return Err(format!(
                    "R6 at {scope} marks the view {view} served, but R1 answers it 404 view_not_served"
                ));
            }
        }
        Ok(format!(
            "{}, {compared}; {} served, none answered view_not_served",
            count(parts.len(), "part"),
            count(served.len(), "view")
        ))
    }
}

/// The obligation of R2's cursor: `first` is what a connection received (events with a cursor),
/// `again` what a reconnect with the cursor of event `k` (counted from 1) received. It holds when
/// `again` repeats no event at or before that cursor and starts with exactly the events of
/// `first` after it, in order (by cursor, name and data). Events `again` holds beyond those are
/// newer and not judged. `Ok` says what held; `Err` names the event that broke it.
pub fn judge_resume(
    first: &[wire::Event],
    k: usize,
    again: &[wire::Event],
) -> Result<String, String> {
    if k == 0 || first.len() <= k {
        return Err(format!(
            "{} events received; the check needs more than {k}",
            first.len()
        ));
    }
    let cursor = first[k - 1].id.clone().unwrap_or_default();
    let before: BTreeSet<&str> = first[..k].iter().filter_map(|e| e.id.as_deref()).collect();
    if let Some(e) = again
        .iter()
        .find(|e| e.id.as_deref().is_some_and(|id| before.contains(id)))
    {
        return Err(format!(
            "after a reconnect from the cursor of event {k} ({cursor}) the source sent event {} again ({}, id {})",
            first.iter().position(|f| f.id == e.id).map_or(0, |p| p + 1),
            e.event,
            e.id.clone().unwrap_or_default()
        ));
    }
    for (i, w) in first[k..].iter().enumerate() {
        let n = k + i + 1;
        match again.get(i) {
            None => {
                return Err(format!(
                    "after a reconnect from the cursor of event {k} event {n} ({}) did not come",
                    w.event
                ));
            }
            Some(g) if g.id != w.id || g.event != w.event || !same_json(&g.data, &w.data) => {
                return Err(format!(
                    "after a reconnect from the cursor of event {k} the source sent {} (id {}) where event {n} {} (id {}) followed",
                    g.event,
                    g.id.clone().unwrap_or_default(),
                    w.event,
                    w.id.clone().unwrap_or_default()
                ));
            }
            Some(_) => {}
        }
    }
    Ok(format!(
        "events {}..{} after the cursor of event {k}, in order",
        k + 1,
        first.len()
    ))
}

/// `1 row`, `2 rows`.
fn count(n: usize, word: &str) -> String {
    if n == 1 {
        format!("1 {word}")
    } else {
        format!("{n} {word}s")
    }
}

fn same_json(a: &str, b: &str) -> bool {
    match (
        serde_json::from_str::<Value>(a),
        serde_json::from_str::<Value>(b),
    ) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

/// Whether an answer is a refusal: 422 with `{"row": {"error": …}}` (naming `error` when given).
fn refusal(r: &wire::Response, body: &Value, error: Option<&str>) -> (Status, String) {
    if r.status != 422 {
        return (
            Status::Failed,
            format!("answered {}, not 422: {}", r.status, r.text()),
        );
    }
    match body["row"]["error"].as_str() {
        None => (
            Status::Failed,
            format!("422 without the refusal's row: {}", r.text()),
        ),
        Some(e) if error.is_some_and(|w| w != e) => (
            Status::Failed,
            format!("refused with {e}, not {}", error.unwrap_or_default()),
        ),
        Some(e) => (Status::Passed, format!("422, refused with {e}")),
    }
}

/// `[{command, allowed, grant_id?}]`.
fn parse_actions(body: &[u8]) -> Result<Vec<(String, bool, Option<String>)>, String> {
    let v: Value = serde_json::from_slice(body).map_err(|e| format!("R5 is not JSON: {e}"))?;
    let arr = v
        .as_array()
        .ok_or_else(|| "R5 is not an array of {command, allowed, grant_id?}".to_string())?;
    arr.iter()
        .map(|e| {
            let cmd = e["command"].as_str();
            let allowed = e["allowed"].as_bool();
            match (cmd, allowed) {
                (Some(c), Some(a)) => {
                    Ok((c.to_string(), a, e["grant_id"].as_str().map(String::from)))
                }
                _ => Err(format!(
                    "R5 holds an entry without command and allowed: {e}"
                )),
            }
        })
        .collect()
}

/// Runs every check of `plan` against the source at `root` (`http://host:port`, scopes below
/// `/scopes/`), with the bearer `token`.
pub fn run(root: &str, plan: &Plan, token: Option<&str>, options: Options) -> Report {
    let mut s = Suite {
        root,
        plan,
        token,
        writes: write_headers(root, &options),
        options,
        checks: Vec::new(),
    };
    s.unauthenticated();
    s.scoped_reads();
    s.placement_views();
    s.feed();
    s.feed_expired();
    s.commands();
    s.actions();
    s.describe();
    Report {
        source: root.to_string(),
        checks: s.checks,
    }
}

/// The checks of a running server against the default control plane of an architecture
/// (`agenticspec ui conform --architecture`), each named by what it requested:
///
/// - `unauthenticated R1|R2|R4|R5 …`: without credentials the answer is 401 with no row.
/// - `R1 <view>[?params] at <scope>`: each read of each part's page answers `{"rows": [...]}`,
///   every row an object of the view's declared shape: its key first, and no field the view does
///   not declare. A failure names the row's key and the field.
/// - `R3 <view> at <architecture>`: the placement views answer rows of their shape.
/// - A row that names its scope in `scope` names the scope read or one below it. A view the
///   source answers with 404 `view_not_served` is skipped, by its name.
/// - `R2 resume <channel> at <architecture>`: a level's channel sends events with a cursor, a
///   qualified name and JSON data, and a reconnect from the cursor of event k gets exactly the
///   events after it, in order, none at or before it.
/// - `R6 at <scope>` at the architecture and at each part: the description names the
///   architecture, its parts are exactly the plane's parts in scope, every view, command and
///   feed it lists is one of the port catalogue's, and no view it marks served answers
///   `view_not_served`; skipped on 404.
/// - `R2 expired <channel> at <architecture>`, for each channel whose retention R6 states: a
///   reconnect from its `expired` cursor is answered 410 `cursor_expired` with no event, and one
///   from its `retained_from` cursor streams; `R2 expired at <architecture>` is skipped when R6
///   states none.
/// - `R5 at <scope>`: the action set of the architecture and of each part is a list of
///   `{command, allowed}`, each allowed command naming its grant; skipped on 404.
/// - `R4 allowed <command> at <scope>`: a command R5 allows there is carried out (`{"row"}`) or
///   refused by the model (422 with an error outside `agentic.authority`), never by the
///   authority evaluator. `R4 withheld <command> at <scope>`: a command R5 withholds is refused,
///   422 with the refusal's row. Both post the input `{}`, which a runtime's model refuses, so
///   nothing changes. With no R5 at all, `R4 <command> at <architecture>` checks the shape of
///   the answer to the first command of the plane.
pub fn run_plane(
    root: &str,
    plane: &crate::plane::Plane,
    token: Option<&str>,
    options: Options,
) -> Report {
    let mut s = PlaneSuite {
        root,
        plane,
        token,
        writes: write_headers(root, &options),
        options,
        checks: Vec::new(),
    };
    s.unauthenticated();
    s.reads();
    s.feed();
    let retention = s.describe();
    s.feed_expired(retention);
    s.actions_and_commands();
    Report {
        source: root.to_string(),
        checks: s.checks,
    }
}

struct PlaneSuite<'a> {
    root: &'a str,
    plane: &'a crate::plane::Plane,
    token: Option<&'a str>,
    options: Options,
    /// `Origin` and the option's headers, sent on every write.
    writes: Vec<(String, String)>,
    checks: Vec<Check>,
}

/// How a 401 without credentials is judged.
fn judge_unauthenticated(r: Result<wire::Response, String>) -> (Status, String) {
    match r {
        Err(e) => (Status::Failed, e),
        Ok(r) if r.status != 401 => (
            Status::Failed,
            format!("answered {} without credentials, not 401", r.status),
        ),
        Ok(r) => {
            let body: Value = serde_json::from_slice(&r.body).unwrap_or(Value::Null);
            if body.get("rows").is_some() || body.get("row").is_some() {
                (Status::Failed, "answered 401 with a row".into())
            } else {
                (Status::Passed, "401, no row".into())
            }
        }
    }
}

impl PlaneSuite<'_> {
    fn push(&mut self, name: String, status: Status, detail: impl Into<String>) {
        self.checks.push(Check {
            name,
            status,
            detail: detail.into(),
        });
    }

    fn url(&self, part: Option<&str>) -> String {
        interface::scope_url(self.root, &self.plane.architecture, part, None)
    }

    fn scope_name(&self, part: Option<&str>) -> String {
        interface::scope_path(&self.plane.architecture, part, None)
    }

    fn auth(&self) -> Option<String> {
        self.token.map(|t| format!("Bearer {t}"))
    }

    fn get(&self, url: &str, authed: bool) -> Result<wire::Response, String> {
        let auth = self.auth();
        let headers: Vec<(&str, &str)> = match (&auth, authed) {
            (Some(a), true) => vec![("Authorization", a.as_str())],
            _ => vec![],
        };
        wire::request("GET", url, &headers, None, self.options.timeout)
            .map_err(|e| format!("GET {url}: {e}"))
    }

    fn post(&self, url: &str, authed: bool) -> Result<wire::Response, String> {
        let auth = self.auth();
        let mut headers: Vec<(&str, &str)> = vec![("Content-Type", "application/json")];
        if let (Some(a), true) = (&auth, authed) {
            headers.push(("Authorization", a.as_str()));
        }
        headers.extend(self.writes.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        wire::request("POST", url, &headers, Some(b"{}"), self.options.timeout)
            .map_err(|e| format!("POST {url}: {e}"))
    }

    fn unauthenticated(&mut self) {
        let part = self.plane.parts.iter().find(|p| !p.reads.is_empty());
        let (path, view) = match part {
            Some(p) => (Some(p.path.clone()), p.reads[0].view.clone()),
            None => (None, "agentic.architecture.Parts".to_string()),
        };
        let scope = self.scope_name(path.as_deref());
        let base = self.url(path.as_deref());
        let (s, d) = judge_unauthenticated(self.get(&format!("{base}/api/views/{view}"), false));
        self.push(format!("unauthenticated R1 {view} at {scope}"), s, d);
        if let Some(channel) = self.plane.channels.first().cloned() {
            let url = format!("{base}/api/channels/{channel}");
            let (s, d) = match wire::subscribe(&url, &[], self.options.timeout) {
                Err(e) => (Status::Failed, format!("GET {url}: {e}")),
                Ok(st) if st.status != 401 => (
                    Status::Failed,
                    format!("answered {} without credentials, not 401", st.status),
                ),
                Ok(st) if st.next(Duration::from_millis(100)).is_some() => (
                    Status::Failed,
                    "streamed an event without credentials".into(),
                ),
                Ok(_) => (Status::Passed, "401, no event".into()),
            };
            self.push(format!("unauthenticated R2 {channel} at {scope}"), s, d);
        }
        if let Some(command) = self.plane.commands.first().cloned() {
            let url = format!("{base}/api/commands/{command}");
            let (s, d) = judge_unauthenticated(self.post(&url, false));
            self.push(format!("unauthenticated R4 {command} at {scope}"), s, d);
        }
        let (s, d) = judge_unauthenticated(self.get(&format!("{base}/api/actions"), false));
        self.push(format!("unauthenticated R5 at {scope}"), s, d);
    }

    /// Whether the answer to a read at `scope` is `{"rows": [...]}` of the view's declared shape,
    /// each row that names its scope (the `scope` field) named for `scope` or a scope below it.
    /// The declared "not served" answer skips the check.
    fn judge_rows(
        &self,
        view: &str,
        url: &str,
        scope: &str,
        r: Result<wire::Response, String>,
    ) -> (Status, String) {
        let r = match r {
            Ok(r) => r,
            Err(e) => return (Status::Failed, e),
        };
        if r.status == 404 && interface::is_view_not_served(&r.body, view) {
            return Unread::NotServed(view.to_string()).judged();
        }
        if r.status != 200 {
            return (
                Status::Failed,
                format!("GET {url} answered {}: {}", r.status, r.text()),
            );
        }
        let rows = match serde_json::from_slice::<Rows>(&r.body) {
            Ok(b) => b.rows,
            Err(e) => {
                return (
                    Status::Failed,
                    format!("GET {url} is not {{\"rows\": [...]}} of row objects: {e}"),
                );
            }
        };
        let field = interface::scope_field();
        let arch = &self.plane.architecture;
        for row in &rows {
            let Some(value) = row.map.get(&field) else {
                continue;
            };
            match interface::named_scope(Some(value), arch) {
                Some(named) if !interface::covers(scope, named) => {
                    return (
                        Status::Failed,
                        format!(
                            "{view} returned the row {} of scope {named}, which is not in scope at {scope}",
                            row.key()
                        ),
                    );
                }
                Some(_) => {}
                None if self
                    .plane
                    .shapes
                    .get(view)
                    .is_some_and(|s| !s.fields.contains(&field)) =>
                {
                    return (
                        Status::Failed,
                        format!(
                            "{view} returned the row {} with {field} {value}, which is no scope of {arch}",
                            row.key()
                        ),
                    );
                }
                None => {}
            }
        }
        let Some(shape) = self.plane.shapes.get(view) else {
            return (
                Status::Passed,
                format!(
                    "{}; the view declares no shape here",
                    count(rows.len(), "row")
                ),
            );
        };
        for (i, row) in rows.iter().enumerate() {
            if row.first.as_deref() != Some(shape.key.as_str()) {
                return (
                    Status::Failed,
                    format!(
                        "row {} of {view} starts with {}, not the view's key {}",
                        i + 1,
                        row.first.as_deref().unwrap_or("no field"),
                        shape.key
                    ),
                );
            }
            if let Some(f) = row
                .map
                .keys()
                .find(|f| !shape.fields.contains(*f) && **f != field)
            {
                return (
                    Status::Failed,
                    format!(
                        "{view} returned the row {} with the field {f}, which the view does not declare",
                        row.key()
                    ),
                );
            }
        }
        (
            Status::Passed,
            format!("{} of the declared shape", count(rows.len(), "row")),
        )
    }

    fn reads(&mut self) {
        let plane = self.plane;
        for part in &plane.parts {
            let scope = self.scope_name(Some(&part.path));
            for read in &part.reads {
                let q = query(&read.params);
                let url = format!("{}/api/views/{}{q}", self.url(Some(&part.path)), read.view);
                let (s, d) = self.judge_rows(&read.view, &url, &scope, self.get(&url, true));
                self.push(format!("R1 {}{q} at {scope}", read.view), s, d);
            }
        }
        let arch = self.scope_name(None);
        for read in &plane.across {
            let q = query(&read.params);
            let url = format!("{}/api/views/{}{q}", self.url(None), read.view);
            let (s, d) = self.judge_rows(&read.view, &url, &arch, self.get(&url, true));
            self.push(format!("R1 {}{q} at {arch}", read.view), s, d);
        }
        for view in interface::r3_views() {
            let url = format!("{}/api/views/{view}", self.url(None));
            let (s, d) = self.judge_rows(&view, &url, &arch, self.get(&url, true));
            self.push(format!("R3 {view} at {arch}"), s, d);
        }
    }

    fn collect(&self, stream: &wire::EventStream, n: usize, deadline: Instant) -> Vec<wire::Event> {
        let mut got = Vec::new();
        while got.len() < n {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            match stream.next(deadline - now) {
                Some(e) => got.push(e),
                None => break,
            }
        }
        got
    }

    fn feed(&mut self) {
        let Some(channel) = self.plane.channels.first().cloned() else {
            return;
        };
        let scope = self.scope_name(None);
        let name = format!("R2 resume {channel} at {scope}");
        let url = format!("{}/api/channels/{channel}", self.url(None));
        let auth = self.auth();
        let mut headers: Vec<(&str, &str)> = Vec::new();
        if let Some(a) = &auth {
            headers.push(("Authorization", a.as_str()));
        }
        let wait = Duration::from_secs(3);
        let first = match wire::subscribe(&url, &headers, self.options.timeout) {
            Err(e) => return self.push(name, Status::Failed, format!("GET {url}: {e}")),
            Ok(s) if s.status != 200 => {
                let d = format!(
                    "GET {url} answered {}: {}",
                    s.status,
                    String::from_utf8_lossy(&s.body)
                );
                return self.push(name, Status::Failed, d);
            }
            Ok(s) => self.collect(&s, 5, Instant::now() + wait),
        };
        if first.len() < 2 {
            let d = format!(
                "the channel sent {} within {} s; resuming needs 2",
                count(first.len(), "event"),
                wait.as_secs()
            );
            return self.push(name, Status::Failed, d);
        }
        for (i, e) in first.iter().enumerate() {
            let bad = if e.id.as_deref().is_none_or(str::is_empty) {
                Some("has no id:")
            } else if !e.event.contains('.') {
                Some("is not named by a qualified event name")
            } else if serde_json::from_str::<Value>(&e.data).is_err() {
                Some("carries data that is not JSON")
            } else {
                None
            };
            if let Some(why) = bad {
                return self.push(
                    name,
                    Status::Failed,
                    format!("event {} ({}) {why}", i + 1, e.event),
                );
            }
        }
        let k = (first.len() - 1).min(3);
        let cursor = first[k - 1].id.clone().unwrap_or_default();
        let header = interface::cursor_header();
        let mut again_headers = headers.clone();
        again_headers.push((header.as_str(), cursor.as_str()));
        let want = first.len() - k;
        let again = match wire::subscribe(&url, &again_headers, self.options.timeout) {
            Err(e) => return self.push(name, Status::Failed, format!("GET {url}: {e}")),
            Ok(s) if s.status != 200 => {
                let d = format!(
                    "a reconnect answered {}: {}",
                    s.status,
                    String::from_utf8_lossy(&s.body)
                );
                return self.push(name, Status::Failed, d);
            }
            Ok(s) => {
                let mut got = self.collect(&s, want, Instant::now() + wait);
                while let Some(e) = s.next(self.options.idle) {
                    got.push(e);
                    if got.len() > want + 8 {
                        break;
                    }
                }
                got
            }
        };
        match judge_resume(&first, k, &again) {
            Ok(d) => self.push(name, Status::Passed, d),
            Err(d) => self.push(name, Status::Failed, d),
        }
    }

    /// `R6 at <scope>` at the architecture and at each part: the description names the plane's
    /// architecture, its parts are exactly the plane's parts in scope (every part at the
    /// architecture, the part itself at a part), every view, command and feed it lists is one of
    /// the port catalogue's, no view it marks served answers `view_not_served` on R1, and the
    /// retention it states (`channels`) is well formed. A source without R6 (404) skips it.
    /// Returns the retention stated at the architecture.
    fn describe(&mut self) -> Vec<(String, String, String)> {
        let [views, commands, events] = catalogue();
        let mut scopes: Vec<Option<String>> = vec![None];
        scopes.extend(self.plane.parts.iter().map(|p| Some(p.path.clone())));
        let mut stated = Vec::new();
        for part in scopes {
            let part = part.as_deref();
            let scope = self.scope_name(part);
            let name = format!("R6 at {scope}");
            let url = format!("{}/api/describe", self.url(part));
            let r = match self.get(&url, true) {
                Ok(r) => r,
                Err(e) => {
                    self.push(name, Status::Failed, e);
                    continue;
                }
            };
            if r.status == 404 {
                self.push(name, Status::Skipped, "the source has no R6 (404)");
                continue;
            }
            if r.status != 200 {
                let d = format!("answered {}: {}", r.status, r.text());
                self.push(name, Status::Failed, d);
                continue;
            }
            let judged = serde_json::from_slice::<Value>(&r.body)
                .map_err(|e| format!("R6 is not JSON: {e}"))
                .and_then(|d| {
                    let held =
                        self.judge_description(&d, part, &scope, [&views, &commands, &events]);
                    held.map(|detail| (detail, judge_channels(&d, &scope).unwrap_or_default()))
                });
            match judged {
                Ok((d, channels)) => {
                    if part.is_none() {
                        stated = channels;
                    }
                    self.push(name, Status::Passed, d);
                }
                Err(d) => self.push(name, Status::Failed, d),
            }
        }
        stated
    }

    fn judge_description(
        &self,
        d: &Value,
        part: Option<&str>,
        scope: &str,
        known: [&BTreeSet<String>; 3],
    ) -> Result<String, String> {
        let arch = &self.plane.architecture;
        if d["architecture_id"].as_str() != Some(arch) {
            return Err(format!(
                "R6 at {scope} names the architecture {}, not {arch}",
                d["architecture_id"]
            ));
        }
        let parts = d["parts"]
            .as_array()
            .ok_or_else(|| format!("R6 at {scope} holds no list parts"))?;
        let described: Vec<&str> = parts.iter().filter_map(|p| p["path"].as_str()).collect();
        if described.len() != parts.len() {
            return Err(format!("R6 at {scope} holds a part without a path"));
        }
        let expected: Vec<&str> = self
            .plane
            .parts
            .iter()
            .map(|p| p.path.as_str())
            .filter(|p| part.is_none_or(|s| s == *p))
            .collect();
        if let Some(p) = expected.iter().find(|p| !described.contains(p)) {
            return Err(format!(
                "R6 at {scope} leaves out the part {p}, which the architecture has there"
            ));
        }
        if let Some(p) = described.iter().find(|p| !expected.contains(p)) {
            return Err(format!(
                "R6 at {scope} lists the part {p}, which the architecture does not have there"
            ));
        }
        let served = judge_surface(parts, scope, known)?;
        judge_channels(d, scope)?;
        for view in &served {
            let url = format!("{}/api/views/{view}", self.url(part));
            if let Ok(r) = self.get(&url, true)
                && r.status == 404
                && interface::is_view_not_served(&r.body, view)
            {
                return Err(format!(
                    "R6 at {scope} marks the view {view} served, but R1 answers it 404 view_not_served"
                ));
            }
        }
        Ok(format!(
            "{}, the parts of the architecture there; {} served, none answered view_not_served",
            count(parts.len(), "part"),
            count(served.len(), "view")
        ))
    }

    /// `R2 expired <channel> at <architecture>` for each channel whose retention R6 states: a
    /// reconnect from its `expired` cursor is answered 410 `cursor_expired` and no event, and one
    /// from its `retained_from` cursor, which it still holds, is a stream. Skipped when R6 states
    /// no retention.
    fn feed_expired(&mut self, stated: Vec<(String, String, String)>) {
        let scope = self.scope_name(None);
        if stated.is_empty() {
            return self.push(
                format!("R2 expired at {scope}"),
                Status::Skipped,
                "R6 states no channel that no longer holds its first events",
            );
        }
        let auth = self.auth();
        let header = interface::cursor_header();
        for (channel, held, expired) in stated {
            let name = format!("R2 expired {channel} at {scope}");
            let url = format!("{}/api/channels/{channel}", self.url(None));
            let from = |cursor: &str| {
                let mut headers: Vec<(&str, &str)> = vec![(header.as_str(), cursor)];
                if let Some(a) = &auth {
                    headers.push(("Authorization", a.as_str()));
                }
                wire::subscribe(&url, &headers, self.options.timeout)
            };
            let (status, detail) =
                judge_expired(from(&expired), &url, &channel, &expired, self.options.idle);
            if status != Status::Passed {
                self.push(name, status, detail);
                continue;
            }
            match from(&held) {
                Ok(s) if s.status == 200 => self.push(
                    name,
                    Status::Passed,
                    format!("{detail}; a reconnect from {held}, the first cursor it holds, streams"),
                ),
                Ok(s) => self.push(
                    name,
                    Status::Failed,
                    format!(
                        "a reconnect to {channel} from {held}, the first cursor R6 says it holds, answered {}: {}",
                        s.status,
                        String::from_utf8_lossy(&s.body)
                    ),
                ),
                Err(e) => self.push(name, Status::Failed, format!("GET {url}: {e}")),
            }
        }
    }

    fn actions_and_commands(&mut self) {
        let plane = self.plane;
        let mut scopes: Vec<Option<String>> = vec![None];
        scopes.extend(self.plane.parts.iter().map(|p| Some(p.path.clone())));
        let mut any_r5 = false;
        let mut any_withheld = false;
        for part in scopes {
            let part = part.as_deref();
            let scope = self.scope_name(part);
            let name = format!("R5 at {scope}");
            let url = format!("{}/api/actions", self.url(part));
            let r = match self.get(&url, true) {
                Ok(r) => r,
                Err(e) => {
                    self.push(name, Status::Failed, e);
                    continue;
                }
            };
            if r.status == 404 {
                self.push(name, Status::Skipped, "the source has no R5 (404)");
                continue;
            }
            if r.status != 200 {
                let d = format!("answered {}: {}", r.status, r.text());
                self.push(name, Status::Failed, d);
                continue;
            }
            let list = match parse_actions(&r.body) {
                Ok(l) => l,
                Err(e) => {
                    self.push(name, Status::Failed, e);
                    continue;
                }
            };
            any_r5 = true;
            if let Some((cmd, _, _)) = list.iter().find(|(_, a, g)| *a && g.is_none()) {
                let d = format!("R5 allows {cmd} at {scope} without the grant it relied on");
                self.push(name, Status::Failed, d);
                continue;
            }
            let allowed = list.iter().filter(|(_, a, _)| *a).count();
            self.push(
                name,
                Status::Passed,
                format!("{allowed} of {} commands allowed", list.len()),
            );
            let prefer = |want: bool| {
                list.iter()
                    .filter(|(_, a, _)| *a == want)
                    .map(|(c, _, _)| c.clone())
                    .min_by_key(|c| !plane.commands.contains(c))
            };
            if let Some(cmd) = prefer(true) {
                let url = format!("{}/api/commands/{cmd}", self.url(part));
                let (s, d) = match self.post(&url, true) {
                    Err(e) => (Status::Failed, e),
                    Ok(r) => judge_allowed(&r, &cmd, &scope),
                };
                self.push(format!("R4 allowed {cmd} at {scope}"), s, d);
            }
            if let Some(cmd) = prefer(false) {
                any_withheld = true;
                let url = format!("{}/api/commands/{cmd}", self.url(part));
                let (s, d) = match self.post(&url, true) {
                    Err(e) => (Status::Failed, e),
                    Ok(r) => {
                        let body: Value = serde_json::from_slice(&r.body).unwrap_or(Value::Null);
                        match refusal(&r, &body, None) {
                            (Status::Failed, d) => (
                                Status::Failed,
                                format!("R5 withholds {cmd} at {scope}, and R4 {d}"),
                            ),
                            ok => ok,
                        }
                    }
                };
                self.push(format!("R4 withheld {cmd} at {scope}"), s, d);
            }
        }
        let arch = self.scope_name(None);
        if any_r5 && !any_withheld {
            self.push(
                format!("R4 withheld at {arch}"),
                Status::Skipped,
                "R5 withholds no command at any scope",
            );
        }
        if !any_r5 && let Some(cmd) = self.plane.commands.first().cloned() {
            let url = format!("{}/api/commands/{cmd}", self.url(None));
            let (s, d) = match self.post(&url, true) {
                Err(e) => (Status::Failed, e),
                Ok(r) => {
                    let body: Value = serde_json::from_slice(&r.body).unwrap_or(Value::Null);
                    match (r.status, body.get("row")) {
                        (200, Some(Value::Object(_) | Value::Null)) => {
                            (Status::Passed, "200 {\"row\"}".to_string())
                        }
                        (422, _) => refusal(&r, &body, None),
                        (s, _) => (
                            Status::Failed,
                            format!("answered {s}, not 200 {{\"row\"}} or 422: {}", r.text()),
                        ),
                    }
                }
            };
            self.push(format!("R4 {cmd} at {arch}"), s, d);
        }
    }
}

/// How the answer to a command R5 allows is judged: carried out, or refused by the model but not
/// by the authority evaluator.
fn judge_allowed(r: &wire::Response, cmd: &str, scope: &str) -> (Status, String) {
    let body: Value = serde_json::from_slice(&r.body).unwrap_or(Value::Null);
    match (r.status, body.get("row")) {
        (200, Some(Value::Object(_) | Value::Null)) => (Status::Passed, "200 {\"row\"}".into()),
        (200, _) => (
            Status::Failed,
            format!("200 without {{\"row\"}}: {}", r.text()),
        ),
        (422, _) => match body["row"]["error"].as_str() {
            None => (
                Status::Failed,
                format!("422 without the refusal's row: {}", r.text()),
            ),
            Some(e) if e.starts_with("agentic.authority.") => (
                Status::Failed,
                format!(
                    "R5 allows {cmd} at {scope}, but R4 refused it by the authority evaluator with {e}"
                ),
            ),
            Some(e) => (
                Status::Passed,
                format!("422, refused by the model with {e}; the authority let it through"),
            ),
        },
        (s, _) => (
            Status::Failed,
            format!(
                "R5 allows {cmd} at {scope}, but R4 answered {s}: {}",
                r.text()
            ),
        ),
    }
}
