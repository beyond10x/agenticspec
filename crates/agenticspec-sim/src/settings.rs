//! The settings a part may carry, per block, each with its type: one table,
//! `blocks/settings.yaml` (`agenticspec-settings/1`), that the check, the contract and the docs
//! read. Where a setting takes the values of an enum a block declares, the table names the enum
//! and its variants are read from the block files (`unavailable::SOURCES`), in snake case.

use crate::doc::{num, parse_duration};
use serde_json::Value;
use std::fmt::Write as _;
use std::sync::OnceLock;

pub const FORMAT: &str = "agenticspec-settings/1";

/// The table as committed.
pub const SOURCE: &str = include_str!("../../../blocks/settings.yaml");

/// The keys of a part that are not settings: its block, and the resolved document of a nested
/// architecture (`nest::INNER`).
pub const NOT_SETTINGS: &[&str] = &["block", crate::nest::INNER];

/// The setting every part may carry whose keys and values are free: what a document records about
/// a part beyond its typed settings. The check takes it as written (a map) and the simulator and
/// the search never read it.
pub const NOTES: &str = "notes";

/// What values a setting takes.
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Number,
    Integer,
    Boolean,
    /// One of these words; `from` is the block enum they come from, if any.
    Enum {
        values: Vec<String>,
        from: Option<String>,
    },
    Duration,
    /// A text, or with `list` a non-empty list of non-empty texts.
    String {
        list: bool,
    },
    /// The name of another part, or a list of names.
    Part {
        list: bool,
    },
    /// A map from the name of a part to a number of at least 0.
    Shares,
    /// A map with exactly the token classes of `agentic.model.TokenPrice` (`profile::TOKEN_CLASSES`),
    /// each a number of at least 0, in USD per million tokens.
    Price,
    /// A map with keys and values of any kind, never typed further and never read.
    Notes,
    /// A window of the run, `{from, until}` (durations from its start, either left out), or a
    /// non-empty list of them.
    Windows,
    /// The shape of a tool call's arguments: a map from an input name (`^[a-z][a-z0-9_]*$`) to
    /// `string`, `integer`, `number` or `boolean`, a trailing `?` for an optional one ([`inputs`]).
    Inputs,
    /// A condition, a trigger's or a grant's (`agentic.shared.Condition`): `all` and `any`, each
    /// a list of comparisons `{field, op, value}` ([`condition`]).
    Condition,
}

/// How one comparison of a condition tests a field (`agentic.shared.ComparisonOp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Equal,
    NotEqual,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
    Defined,
    NotDefined,
}

/// Each comparison operator by its word.
pub const OPS: &[(&str, Op)] = &[
    ("equal", Op::Equal),
    ("not_equal", Op::NotEqual),
    ("less", Op::Less),
    ("less_or_equal", Op::LessOrEqual),
    ("greater", Op::Greater),
    ("greater_or_equal", Op::GreaterOrEqual),
    ("defined", Op::Defined),
    ("not_defined", Op::NotDefined),
];

impl Op {
    pub fn word(self) -> &'static str {
        OPS.iter().find(|(_, o)| *o == self).map_or("", |(w, _)| *w)
    }

    /// The operator a condition writes, as the word or as the block's variant (`NotEqual`).
    pub fn of(w: &str) -> Option<Op> {
        let w = if is_variant(w) {
            snake(w)
        } else {
            w.to_string()
        };
        OPS.iter().find(|(x, _)| *x == w).map(|(_, o)| *o)
    }

    /// Whether the comparison takes a value: every operator but defined and not_defined.
    pub fn takes_value(self) -> bool {
        !matches!(self, Op::Defined | Op::NotDefined)
    }
}

/// One comparison of a field with a literal (`agentic.shared.Comparison`).
#[derive(Debug, Clone, PartialEq)]
pub struct Comparison {
    pub field: String,
    pub op: Op,
    /// The literal in its wire form; none for defined and not_defined.
    pub value: Option<String>,
}

/// A condition, a trigger's or a grant's (`agentic.shared.Condition`): it holds when every
/// comparison of `all` holds and, when `any` names comparisons, one of them holds.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Condition {
    pub all: Vec<Comparison>,
    pub any: Vec<Comparison>,
}

impl Condition {
    pub fn comparisons(&self) -> impl Iterator<Item = &Comparison> {
        self.all.iter().chain(&self.any)
    }
}

/// The condition `v` writes, or why it is none: a map of `all` and `any`, each a list of
/// comparisons `{field, op, value}` with a non-empty field, an operator of
/// `agentic.shared.ComparisonOp` and a value (a text, number or boolean) exactly when the
/// operator takes one.
pub fn condition(v: &Value) -> Result<Condition, String> {
    let o = v
        .as_object()
        .ok_or_else(|| "a map of `all` and `any`".to_string())?;
    if let Some(k) = o.keys().find(|k| *k != "all" && *k != "any") {
        return Err(format!("a map of `all` and `any`, not `{k}`"));
    }
    let list = |key: &str| -> Result<Vec<Comparison>, String> {
        let Some(xs) = o.get(key) else {
            return Ok(Vec::new());
        };
        let xs = xs
            .as_array()
            .ok_or_else(|| format!("`{key}`: a list of comparisons"))?;
        xs.iter()
            .enumerate()
            .map(|(i, c)| comparison(c).map_err(|e| format!("`{key}.{i}`: {e}")))
            .collect()
    };
    let c = Condition {
        all: list("all")?,
        any: list("any")?,
    };
    if c.comparisons().next().is_none() {
        return Err("a condition with at least one comparison".to_string());
    }
    Ok(c)
}

fn comparison(c: &Value) -> Result<Comparison, String> {
    let o = c
        .as_object()
        .ok_or_else(|| "a comparison `{field, op, value}`".to_string())?;
    if let Some(k) = o
        .keys()
        .find(|k| !["field", "op", "value"].contains(&k.as_str()))
    {
        return Err(format!("a comparison `{{field, op, value}}`, not `{k}`"));
    }
    let field = c["field"]
        .as_str()
        .filter(|f| !f.is_empty())
        .ok_or_else(|| "a comparison names its `field`".to_string())?
        .to_string();
    let words: Vec<&str> = OPS.iter().map(|(w, _)| *w).collect();
    let op = c["op"]
        .as_str()
        .and_then(Op::of)
        .ok_or_else(|| format!("`op` is one of {}", words.join(", ")))?;
    let value = match &c["value"] {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        other => return Err(format!("`value` {other} is no literal")),
    };
    match (op.takes_value(), &value) {
        (true, None) => Err(format!("`{}` compares with a `value`", op.word())),
        (false, Some(_)) => Err(format!("`{}` takes no `value`", op.word())),
        _ => Ok(Comparison { field, op, value }),
    }
}

/// The type of a setting.
#[derive(Debug, Clone, PartialEq)]
pub struct Type {
    pub kind: Kind,
    pub unit: Option<String>,
    /// For a number or integer, the bound; for a duration, the bound in seconds.
    pub min: Option<f64>,
    pub max: Option<f64>,
}

/// The ports of the contract a setting narrows.
#[derive(Debug, Clone, PartialEq)]
pub enum Narrows {
    None,
    /// Every port the part uses.
    All,
    Ports(Vec<String>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Setting {
    pub name: String,
    pub ty: Type,
    pub default: Option<Value>,
    /// The block refuses a part without it: `agenticspec sim check` refuses a part that lacks
    /// the setting (`setting_invalid`). A required setting has no default.
    pub required: bool,
    /// Beside `required`: the enum setting of the same block, and its words, for which the part
    /// need not name this setting (a pool of kind `queue` sets no claim time limit).
    pub unless: Option<(String, Vec<String>)>,
    pub narrows: Narrows,
    pub summary: String,
}

impl Setting {
    /// Whether part `p` must name this setting: it is required, and no `unless` word is the
    /// value (or a marked place's value) of the setting `unless` names.
    pub fn required_of(&self, p: &Value) -> bool {
        if !self.required {
            return false;
        }
        let Some((key, words)) = &self.unless else {
            return true;
        };
        let lifted = crate::check::value(&p[key.as_str()])
            .as_str()
            .is_some_and(|w| {
                let w = if is_variant(w) {
                    snake(w)
                } else {
                    w.to_string()
                };
                words.contains(&w)
            });
        !lifted
    }
}

/// The settings of the parts of one block.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    /// The block as a part writes it (`pool`).
    pub kind: String,
    /// The block's domain (`agentic.resource`).
    pub domain: String,
    pub settings: Vec<Setting>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    /// The settings every part may carry, whatever its block.
    pub every_part: Vec<Setting>,
    pub blocks: Vec<Block>,
}

/// A variant of an enum as a document writes it: `AgentMessage` is `agent_message`.
pub fn snake(variant: &str) -> String {
    let mut out = String::new();
    for (i, c) in variant.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

/// The variants of enum `name` of the blocks, in snake case, or `None` when no block declares it.
///
/// Only a block file whose text declares the enum (`name: <enum>`) is parsed: parsing every block
/// file costs about 0.8 s in a test build, and the settings table is read once in each test
/// process.
pub fn enum_variants(name: &str) -> Option<Vec<String>> {
    let declared = format!("name: {name}");
    for (_, text) in crate::unavailable::SOURCES {
        if !text.contains(&declared) {
            continue;
        }
        let Ok(doc) = serde_yaml_ng::from_str::<Value>(text) else {
            continue;
        };
        let found = doc["types"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|t| t["name"] == name && t["kind"] == "enum");
        if let Some(t) = found {
            return Some(
                t["variants"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v.as_str().or_else(|| v["name"].as_str()))
                    .map(snake)
                    .collect(),
            );
        }
    }
    None
}

/// The ports of the contract a setting may narrow: those of `blocks/ports.json`, built in.
fn ports() -> &'static [String] {
    static PORTS: OnceLock<Vec<String>> = OnceLock::new();
    PORTS.get_or_init(|| {
        let doc: Value =
            serde_json::from_str(include_str!("../../../blocks/ports.json")).unwrap_or_default();
        doc["ports"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|p| p["name"].as_str().map(str::to_string))
            .collect()
    })
}

/// The non-empty list of distinct words under `key`, or why it is not one.
fn words(at: &str, key: &str, v: &Value) -> Result<Vec<String>, String> {
    let list = v
        .as_array()
        .filter(|l| !l.is_empty())
        .ok_or_else(|| format!("{at}: `{key}` is {v}, expected a non-empty list of words"))?;
    let mut out: Vec<String> = Vec::new();
    for x in list {
        let w = x
            .as_str()
            .filter(|w| !w.is_empty())
            .ok_or_else(|| format!("{at}: `{key}` holds {x}, which is no word"))?;
        if out.iter().any(|o| o == w) {
            return Err(format!("{at}: `{key}` holds `{w}` twice"));
        }
        out.push(w.to_string());
    }
    Ok(out)
}

/// The keys only some types take, and the types that take each.
const TYPED_KEYS: &[(&str, &[&str])] = &[
    ("min", &["number", "integer", "duration"]),
    ("max", &["number", "integer", "duration"]),
    ("unit", &["number", "integer"]),
    ("list", &["string", "part"]),
    ("enum", &["enum"]),
    ("values", &["enum"]),
];

fn setting(at: &str, v: &Value) -> Result<Setting, String> {
    let name = v["name"]
        .as_str()
        .ok_or_else(|| format!("{at}: a setting without `name`"))?
        .to_string();
    let at = format!("{at}.{name}");
    const KEYS: &[&str] = &[
        "name", "type", "unit", "min", "max", "default", "required", "unless", "enum", "values",
        "list", "narrows", "summary",
    ];
    if let Some(k) = v
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, _)| k)
        .find(|k| !KEYS.contains(&k.as_str()))
    {
        return Err(format!("{at}: unknown key `{k}`"));
    }
    let bound = |key: &str| -> Result<Option<f64>, String> {
        match &v[key] {
            Value::Null => Ok(None),
            b => num(b)
                .map(Some)
                .ok_or_else(|| format!("{at}: `{key}` is not a number or duration")),
        }
    };
    let ty = v["type"].as_str().unwrap_or("");
    for (key, types) in TYPED_KEYS {
        if !v[*key].is_null() && !types.contains(&ty) {
            return Err(format!(
                "{at}: `{key}` belongs to a setting of type {}, not {ty}",
                types.join(" or ")
            ));
        }
    }
    if !v["list"].is_null() && !v["list"].is_boolean() {
        return Err(format!(
            "{at}: `list` is {}, expected true or false",
            v["list"]
        ));
    }
    if !v["unit"].is_null() && !v["unit"].is_string() {
        return Err(format!("{at}: `unit` is {}, expected a text", v["unit"]));
    }
    if !v["required"].is_null() && !v["required"].is_boolean() {
        return Err(format!(
            "{at}: `required` is {}, expected true or false",
            v["required"]
        ));
    }
    if v["required"] == true && !v["default"].is_null() {
        return Err(format!(
            "{at}: `required` and `default` together: a part that must name the setting takes no default"
        ));
    }
    let unless = match &v["unless"] {
        Value::Null => None,
        _ if v["required"] != true => {
            return Err(format!(
                "{at}: `unless` lifts a requirement, so it stands beside `required: true`"
            ));
        }
        Value::Object(o) if o.len() == 1 => {
            let (key, words_of) = o.iter().next().expect("one entry");
            Some((key.clone(), words(&at, "unless", words_of)?))
        }
        other => {
            return Err(format!(
                "{at}: `unless` is {other}, expected one setting with a list of its words"
            ));
        }
    };
    let kind = match v["type"].as_str() {
        Some("number") => Kind::Number,
        Some("integer") => Kind::Integer,
        Some("boolean") => Kind::Boolean,
        Some("duration") => Kind::Duration,
        Some("string") => Kind::String {
            list: v["list"] == true,
        },
        Some("shares") => Kind::Shares,
        Some("price") => Kind::Price,
        Some("notes") => Kind::Notes,
        Some("windows") => Kind::Windows,
        Some("condition") => Kind::Condition,
        Some("inputs") => Kind::Inputs,
        Some("part") => Kind::Part {
            list: v["list"] == true,
        },
        Some("enum") => match (v["enum"].as_str(), v["values"].is_null()) {
            (Some(e), true) => {
                let values = enum_variants(e)
                    .ok_or_else(|| format!("{at}: no block declares the enum `{e}`"))?;
                if values.is_empty() {
                    return Err(format!("{at}: the enum `{e}` has no values"));
                }
                Kind::Enum {
                    values,
                    from: Some(e.to_string()),
                }
            }
            (None, false) if v["enum"].is_null() => Kind::Enum {
                values: words(&at, "values", &v["values"])?,
                from: None,
            },
            _ => {
                return Err(format!(
                    "{at}: an enum names `enum` or `values`, one of them"
                ));
            }
        },
        other => return Err(format!("{at}: unknown type {other:?}")),
    };
    let narrows = match &v["narrows"] {
        Value::Null => Narrows::None,
        Value::String(s) if s == "all" => Narrows::All,
        Value::Array(_) => {
            let named = words(&at, "narrows", &v["narrows"])?;
            if let Some(p) = named.iter().find(|p| !ports().contains(p)) {
                return Err(format!(
                    "{at}: narrows `{p}`, which is no port of the contract ({})",
                    ports().join(", ")
                ));
            }
            Narrows::Ports(named)
        }
        other => {
            return Err(format!(
                "{at}: narrows {other}, expected `all` or a list of ports"
            ));
        }
    };
    let s = Setting {
        name,
        ty: Type {
            kind,
            unit: v["unit"].as_str().map(str::to_string),
            min: bound("min")?,
            max: bound("max")?,
        },
        default: (!v["default"].is_null()).then(|| v["default"].clone()),
        required: v["required"] == true,
        unless,
        narrows,
        summary: v["summary"].as_str().unwrap_or("").to_string(),
    };
    if let (Some(a), Some(b)) = (s.ty.min, s.ty.max)
        && a > b
    {
        return Err(format!(
            "{at}: min {} is above max {}: no value is in range",
            plain(a),
            plain(b)
        ));
    }
    if let Some(d) = &s.default {
        s.ty.accepts(d)
            .map_err(|e| format!("{at}: default {d}: {e}"))?;
    }
    Ok(s)
}

fn settings(at: &str, v: &Value) -> Result<Vec<Setting>, String> {
    let list = v
        .as_array()
        .ok_or_else(|| format!("{at}: expected a list of settings"))?;
    let out: Vec<Setting> = list
        .iter()
        .map(|s| setting(at, s))
        .collect::<Result<_, _>>()?;
    for (i, s) in out.iter().enumerate() {
        if out[..i].iter().any(|o| o.name == s.name) {
            return Err(format!("{at}: setting `{}` is declared twice", s.name));
        }
    }
    for s in &out {
        let Some((key, words)) = &s.unless else {
            continue;
        };
        let at = format!("{at}.{}", s.name);
        let Some(on) = out.iter().find(|o| &o.name == key) else {
            return Err(format!(
                "{at}: `unless` names `{key}`, which is no setting of the block"
            ));
        };
        let Kind::Enum { values, .. } = &on.ty.kind else {
            return Err(format!(
                "{at}: `unless` names `{key}`, which is no enum setting"
            ));
        };
        if let Some(w) = words.iter().find(|w| !values.contains(w)) {
            return Err(format!(
                "{at}: `unless` names `{w}`, which is no word of `{key}` ({})",
                values.join(", ")
            ));
        }
    }
    Ok(out)
}

/// Reads a table in the `agenticspec-settings/1` format.
pub fn parse(text: &str) -> Result<Table, String> {
    let doc: Value = serde_yaml_ng::from_str(text).map_err(|e| e.to_string())?;
    if doc["format"] != FORMAT {
        return Err(format!("format {}, expected {FORMAT}", doc["format"]));
    }
    let every_part = settings("every_part", &doc["every_part"])?;
    let mut blocks = Vec::new();
    for b in doc["blocks"].as_array().into_iter().flatten() {
        let kind = b["kind"]
            .as_str()
            .ok_or("blocks: an entry without `kind`")?
            .to_string();
        let domain = b["domain"]
            .as_str()
            .ok_or_else(|| format!("blocks.{kind}: no `domain`"))?
            .to_string();
        let own = settings(&format!("blocks.{kind}"), &b["settings"])?;
        if let Some(s) = own
            .iter()
            .find(|s| every_part.iter().any(|e| e.name == s.name))
        {
            return Err(format!(
                "blocks.{kind}: `{}` is a setting of every part already",
                s.name
            ));
        }
        if blocks.iter().any(|x: &Block| x.kind == kind) {
            return Err(format!("blocks: `{kind}` is listed twice"));
        }
        blocks.push(Block {
            kind,
            domain,
            settings: own,
        });
    }
    Ok(Table { every_part, blocks })
}

/// The committed table, read once.
pub fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| parse(SOURCE).unwrap_or_else(|e| panic!("blocks/settings.yaml: {e}")))
}

fn bounds(t: &Type, show: impl Fn(f64) -> String) -> String {
    match (t.min, t.max) {
        (Some(a), Some(b)) => format!(" from {} to {}", show(a), show(b)),
        (Some(a), None) => format!(" of at least {}", show(a)),
        (None, Some(b)) => format!(" of at most {}", show(b)),
        (None, None) => String::new(),
    }
}

fn plain(x: f64) -> String {
    crate::doc::number(x).to_string()
}

impl Type {
    /// The bounds in words, without the unit: ` from 0 to 1`, ` of at least 0`, or nothing.
    pub fn range(&self) -> String {
        match &self.kind {
            Kind::Number | Kind::Integer => bounds(self, plain),
            Kind::Duration => bounds(self, crate::doc::format_duration),
            _ => String::new(),
        }
    }

    /// The type in words: `an integer of at least 0 (slots)`.
    pub fn describe(&self) -> String {
        let mut s = match &self.kind {
            Kind::Number => format!("a number{}", self.range()),
            Kind::Integer => format!("an integer{}", self.range()),
            Kind::Boolean => "true or false".to_string(),
            Kind::Enum { values, .. } => format!("one of {}", values.join(", ")),
            Kind::Duration => format!("a duration{}", self.range()),
            Kind::String { list: false } => "a text".to_string(),
            Kind::String { list: true } => "a non-empty list of texts".to_string(),
            Kind::Part { list: false } => "the name of a part".to_string(),
            Kind::Part { list: true } => "a list of names of parts".to_string(),
            Kind::Shares => "a map from model parts to shares of at least 0".to_string(),
            Kind::Price => format!(
                "a map of {} to numbers of at least 0 (USD per million tokens), with no other key",
                classes()
            ),
            Kind::Notes => "a map of free keys and values, never read".to_string(),
            Kind::Windows => "a window of the run `{from, until}`, durations from its start, either left out and `until` after `from`, or a non-empty list of them".to_string(),
            Kind::Inputs => format!("a map from input names (^[a-z][a-z0-9_]*$) to {}, each with a trailing `?` when optional", INPUT_TYPES.join(", ")),
            Kind::Condition => format!("a condition `{{all, any}}`, each a list of comparisons `{{field, op, value}}`, op one of {}", OPS.iter().map(|(w, _)| *w).collect::<Vec<_>>().join(", ")),
        };
        if let Some(u) = &self.unit {
            let _ = write!(s, " ({u})");
        }
        s
    }

    /// The type as a table cell names it: `integer`, `enum`, `part list`.
    pub fn name(&self) -> &'static str {
        match &self.kind {
            Kind::Number => "number",
            Kind::Integer => "integer",
            Kind::Boolean => "boolean",
            Kind::Enum { .. } => "enum",
            Kind::Duration => "duration",
            Kind::String { list: false } => "string",
            Kind::String { list: true } => "string list",
            Kind::Part { list: false } => "part",
            Kind::Part { list: true } => "part list",
            Kind::Shares => "shares",
            Kind::Price => "price",
            Kind::Notes => "notes",
            Kind::Windows => "windows",
            Kind::Condition => "condition",
            Kind::Inputs => "inputs",
        }
    }

    fn within(&self, x: f64) -> bool {
        self.min.is_none_or(|m| x >= m) && self.max.is_none_or(|m| x <= m)
    }

    /// Whether `v` is a value of the type; the error says what was expected.
    pub fn accepts(&self, v: &Value) -> Result<(), String> {
        let ok = match &self.kind {
            Kind::Number => v.as_f64().is_some_and(|x| self.within(x)),
            Kind::Integer => v
                .as_f64()
                .is_some_and(|x| x.fract() == 0.0 && self.within(x)),
            Kind::Boolean => v.is_boolean(),
            // A word in snake case, or the variant as the block writes it (`Execute`).
            Kind::Enum { values, from } => v.as_str().is_some_and(|w| {
                values.iter().any(|x| x == w)
                    || (from.is_some() && is_variant(w) && values.contains(&snake(w)))
            }),
            Kind::Duration => match v {
                Value::Number(n) => n.as_f64().is_some_and(|x| self.within(x)),
                Value::String(s) => parse_duration(s).is_some_and(|x| self.within(x)),
                _ => false,
            },
            Kind::String { list: false } => v.is_string(),
            Kind::String { list: true } => v.as_array().is_some_and(|xs| {
                !xs.is_empty() && xs.iter().all(|x| x.as_str().is_some_and(|s| !s.is_empty()))
            }),
            Kind::Part { list } => match v {
                Value::String(s) => !s.is_empty(),
                Value::Array(xs) => {
                    *list && xs.iter().all(|x| x.as_str().is_some_and(|s| !s.is_empty()))
                }
                _ => false,
            },
            Kind::Shares => v.as_object().is_some_and(|o| {
                o.values()
                    .all(|x| num(crate::check::value(x)).is_some_and(|x| x >= 0.0))
            }),
            Kind::Price => price(v).is_some(),
            Kind::Notes => v.is_object(),
            Kind::Windows => windows(v).is_some(),
            Kind::Inputs => inputs(v).is_some(),
            Kind::Condition => {
                return condition(v)
                    .map(|_| ())
                    .map_err(|e| format!("{} ({e})", self.describe()));
            }
        };
        if ok { Ok(()) } else { Err(self.describe()) }
    }
}

/// The windows `(from, until)` in seconds of a value of type windows, in the order written: one
/// window `{from, until}` or a non-empty list of them, `from` 0 and `until` infinite when left
/// out; `None` for any other value, a key other than the two, a negative bound or a window that
/// does not run forward.
pub fn windows(v: &Value) -> Option<Vec<(f64, f64)>> {
    let one = |w: &Value| -> Option<(f64, f64)> {
        let o = w.as_object()?;
        if o.keys().any(|k| k != "from" && k != "until") {
            return None;
        }
        let bound = |k: &str, none: f64| match o.get(k) {
            None => Some(none),
            Some(x) => num(x).filter(|x| *x >= 0.0),
        };
        let (from, until) = (bound("from", 0.0)?, bound("until", f64::INFINITY)?);
        (until > from).then_some((from, until))
    };
    match v {
        Value::Array(xs) if !xs.is_empty() => xs.iter().map(one).collect(),
        Value::Object(_) => one(v).map(|w| vec![w]),
        _ => None,
    }
}

/// The types an input of a tool call takes (type inputs).
pub const INPUT_TYPES: &[&str] = &["string", "integer", "number", "boolean"];

/// One input of a tool call: its type and whether a call may leave it out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
    pub name: String,
    pub ty: &'static str,
    pub optional: bool,
}

/// The inputs of a value of type inputs, by name: a map from a name `^[a-z][a-z0-9_]*$` to one
/// of [`INPUT_TYPES`], a trailing `?` for an optional one; `None` for any other value.
pub fn inputs(v: &Value) -> Option<Vec<Input>> {
    let name_ok = |n: &str| {
        let mut chars = n.chars();
        chars.next().is_some_and(|c| c.is_ascii_lowercase())
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    };
    v.as_object()?
        .iter()
        .map(|(name, t)| {
            let t = t.as_str()?;
            let (base, optional) = match t.strip_suffix('?') {
                Some(base) => (base, true),
                None => (t, false),
            };
            let ty = INPUT_TYPES.iter().find(|x| **x == base)?;
            name_ok(name).then(|| Input {
                name: name.clone(),
                ty,
                optional,
            })
        })
        .collect()
}

/// The token classes a price names, in words: `input, cache_read, cache_write and output`.
fn classes() -> String {
    let c = crate::profile::TOKEN_CLASSES;
    format!("{} and {}", c[..c.len() - 1].join(", "), c[c.len() - 1])
}

/// The prices of a value of type price, in the order of `profile::TOKEN_CLASSES` and in its unit
/// (USD per million tokens): a map with exactly the four classes, each a number of at least 0 (a
/// marked place's value counts); `None` for any other value.
pub fn price(v: &Value) -> Option<[f64; 4]> {
    let o = v.as_object()?;
    let classes = crate::profile::TOKEN_CLASSES;
    if o.len() != classes.len() {
        return None;
    }
    let mut out = [0.0; 4];
    for (i, class) in classes.iter().enumerate() {
        out[i] = o
            .get(*class)
            .and_then(|x| crate::check::value(x).as_f64())
            .filter(|x| *x >= 0.0)?;
    }
    Some(out)
}

/// Whether `w` is written as an enum variant is: `Execute`, `AgentMessage`.
fn is_variant(w: &str) -> bool {
    w.starts_with(|c: char| c.is_ascii_uppercase()) && w.chars().all(|c| c.is_ascii_alphanumeric())
}

/// The word of a block's enum that `v` writes as the block writes the variant, if it does.
fn word_of(values: &[String], v: &Value) -> Option<String> {
    let w = v.as_str().filter(|w| is_variant(w))?;
    let word = snake(w);
    values.contains(&word).then_some(word)
}

/// `doc` with every setting of a block's enum in its one spelling, the word: a variant as the
/// block writes it (`SharedReadOnly`, `Execute`) becomes `shared_read_only`, `execute`, as the
/// value of a part, of a marked place and among its candidates, in a resolved nested document
/// too. The check takes both spellings; every reader after it reads this one. A word of
/// `values`, a value outside the type and a part of a block the table does not list stay as
/// written.
pub fn canonical(doc: &Value) -> Value {
    let mut out = doc.clone();
    canonicalize(&mut out);
    out
}

fn canonicalize(doc: &mut Value) {
    let table = table();
    let Some(parts) = doc.get_mut("parts").and_then(Value::as_object_mut) else {
        return;
    };
    for p in parts.values_mut() {
        let Some(part) = p.as_object_mut() else {
            continue;
        };
        if let Some(inner) = part.get_mut(crate::nest::INNER) {
            canonicalize(inner);
        }
        let Some(block) = part
            .get("block")
            .and_then(Value::as_str)
            .map(str::to_string)
        else {
            continue;
        };
        for (key, v) in part.iter_mut() {
            let Some(Kind::Enum {
                values,
                from: Some(_),
            }) = table.setting(&block, key).map(|s| &s.ty.kind)
            else {
                continue;
            };
            let fix = |x: &mut Value| {
                if let Some(w) = word_of(values, x) {
                    *x = Value::String(w);
                }
            };
            if v.get("vary").is_some() {
                if let Some(x) = v.get_mut("value") {
                    fix(x);
                }
                if let Some(Value::Array(xs)) = v.get_mut("vary") {
                    xs.iter_mut().for_each(fix);
                }
            } else {
                fix(v);
            }
        }
    }
}

impl Table {
    /// The settings of the parts of `kind`, when the table lists the block.
    pub fn block(&self, kind: &str) -> Option<&Block> {
        self.blocks.iter().find(|b| b.kind == kind)
    }

    /// The blocks whose parts belong to `domain`, in the table's order (`agentic.trigger`:
    /// trigger, schedule).
    pub fn of_domain<'a>(&'a self, domain: &'a str) -> impl Iterator<Item = &'a Block> + 'a {
        self.blocks.iter().filter(move |b| b.domain == domain)
    }

    /// Setting `name` of a part of `kind`: its block's own, else one of every part. A block the
    /// table does not list (a block of a pack) takes only the settings of every part.
    pub fn setting(&self, kind: &str, name: &str) -> Option<&Setting> {
        self.block(kind)
            .and_then(|b| b.settings.iter().find(|s| s.name == name))
            .or_else(|| self.every_part.iter().find(|s| s.name == name))
    }

    /// The names a part of `kind` may carry: its block's own, then those of every part.
    pub fn names(&self, kind: &str) -> Vec<&str> {
        self.block(kind)
            .into_iter()
            .flat_map(|b| b.settings.iter())
            .chain(self.every_part.iter())
            .map(|s| s.name.as_str())
            .collect()
    }

    /// The settings of a part of `kind` the contract copies into `port`, in the table's order.
    pub fn narrowing(&self, kind: &str, port: &str) -> Vec<&str> {
        self.block(kind)
            .into_iter()
            .flat_map(|b| b.settings.iter())
            .filter(|s| match &s.narrows {
                Narrows::None => false,
                Narrows::All => true,
                Narrows::Ports(ps) => ps.iter().any(|p| p == port),
            })
            .map(|s| s.name.as_str())
            .collect()
    }

    /// One line per setting, with its type resolved: what a result's digest reads.
    pub fn canonical(&self) -> String {
        let mut out = String::new();
        let mut line = |kind: &str, s: &Setting| {
            let _ = writeln!(out, "{kind}.{}: {}", s.name, s.ty.describe());
        };
        for s in &self.every_part {
            line("*", s);
        }
        for b in &self.blocks {
            for s in &b.settings {
                line(&b.kind, s);
            }
        }
        out
    }
}
