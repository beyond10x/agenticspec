//! Structural check of an architecture document, before any simulation.
//!
//! Each refusal is named by its rule; the rule is also the gate KPI that counts it.

use crate::doc::num;
use serde_json::Value;
use std::collections::{BTreeSet, VecDeque};
use std::fmt;
use std::sync::OnceLock;

/// The domain of the architecture block, the one source of the part kinds and of what a link
/// carries.
const DOMAIN: &str = include_str!("../../../blocks/9-composition/architecture.yaml");

/// The variants of enum `name` of the domain, in snake case and in the order it declares them.
fn variants(name: &str) -> Vec<String> {
    let doc: Value = serde_yaml_ng::from_str(DOMAIN).unwrap_or(Value::Null);
    doc["types"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|t| t["name"] == name)
        .and_then(|t| t["variants"].as_array())
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(crate::settings::snake)
        .collect()
}

/// The blocks a part may instantiate: the variants of `agentic.architecture.PartKind`.
pub fn part_kinds() -> &'static [String] {
    static KINDS: OnceLock<Vec<String>> = OnceLock::new();
    KINDS.get_or_init(|| variants("agentic.architecture.PartKind"))
}

/// The blocks of the packs a part may instantiate too, as a field's architecture writes them:
/// the domain of a pack block without `agentic.` (`scm.change`). Read from the block files built
/// into the crate (`unavailable::SOURCES`, held equal to the root `ess-inputs.yaml`).
pub fn pack_blocks() -> &'static [String] {
    static PACKS: OnceLock<Vec<String>> = OnceLock::new();
    PACKS.get_or_init(|| {
        crate::unavailable::SOURCES
            .iter()
            .filter(|(path, _)| path.starts_with("packs/"))
            .filter_map(|(_, text)| {
                let doc: Value = serde_yaml_ng::from_str(text).ok()?;
                let domain = doc["domain"].as_str()?;
                Some(
                    domain
                        .strip_prefix("agentic.")
                        .unwrap_or(domain)
                        .to_string(),
                )
            })
            .collect()
    })
}

/// Whether a part may instantiate `block`: a part kind or a block of a pack.
pub fn is_part_block(block: &str) -> bool {
    part_kinds().iter().any(|k| k == block) || pack_blocks().iter().any(|k| k == block)
}

/// What a link may carry: the variants of `agentic.architecture.Carries`.
pub fn carries() -> &'static [String] {
    static CARRIES: OnceLock<Vec<String>> = OnceLock::new();
    CARRIES.get_or_init(|| variants("agentic.architecture.Carries"))
}

/// One refusal of an architecture, with the part it concerns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// A link's `from`, `to`, `over`, `as` or `under` names no part.
    UnknownLinkPart { link: usize, part: String },
    /// A part's `block` is not a part kind of the domain.
    UnknownBlock { part: String, block: String },
    /// A link's `carries` is not a value of the domain; `part` is the link's `from`.
    UnknownCarries {
        link: usize,
        part: String,
        carries: String,
    },
    /// A part carries a setting its block does not declare (`blocks/settings.yaml`).
    SettingUnknown {
        part: String,
        block: String,
        setting: String,
    },
    /// A part's setting has a value outside the type its block declares; `expected` is the type
    /// in words.
    SettingInvalid {
        part: String,
        setting: String,
        value: String,
        expected: String,
    },
    /// A question part names a `decision_kind` the architecture does not declare under
    /// `decision_kinds`.
    DecisionKindUnknown {
        part: String,
        kind: String,
        declared: Vec<String>,
    },
    /// An entry of `endpoints` (or the key itself) that is no endpoint: a name that is no
    /// destination name or that a part has, a key other than `summary` and `ingress`, an
    /// `ingress` that names no ingress in effect, or one name a nested architecture declares
    /// otherwise; `part` is the endpoint's name (`endpoints` for the key).
    EndpointInvalid { part: String, detail: String },
    /// A part's `per` names no part.
    PerWithoutPart { part: String, names: String },
    /// A part's `acts_for` names no part.
    ActsForWithoutPart { part: String, names: String },
    /// A part's `egress` names no part and no endpoint.
    EgressWithoutPart { part: String, names: String },
    /// A tool or model part's `via` names no endpoint.
    ViaWithoutEndpoint {
        part: String,
        names: String,
        declared: Vec<String>,
    },
    /// An agent part reaches no model part over `model_call` links.
    AgentWithoutModelPath { part: String },
    /// A `question` link ends at a part that cannot answer (only principals and agents answer).
    QuestionWithoutAnswerer { link: usize, part: String },
    /// In an architecture that has a principal part, a `question` link ends at an agent that acts
    /// for no principal and has no `question` link of its own to a principal part, to which it
    /// would forward what it cannot answer. Its rule is `question_without_answerer`, as the
    /// block names it.
    QuestionNotForwarded { link: usize, part: String },
    /// In an architecture that has a principal part, a part on the border that no principal
    /// part links to and no `grant` link reaches.
    NotReachedByPrincipal { part: String },
    /// A `review` link ends at a part that is not an agent with `role: reviewer`.
    ReviewWithoutReviewer { link: usize, part: String },
    /// `border` names no part.
    BorderWithoutPart { part: String },
    /// A `trigger` link starts at a part that is neither a trigger nor a schedule; `time_source`
    /// when that part is a time source, which a runtime reads and which starts no run.
    TriggerSourceNotTrigger {
        link: usize,
        part: String,
        time_source: bool,
    },
    /// A `trigger` link ends at a part that is not an agent, a runtime or a process.
    TriggerTargetNotAgent { link: usize, part: String },
    /// A trigger part names no source it can fire on.
    TriggerWithoutSource { part: String, detail: String },
    /// A trigger's policy and `max_parallel` do not fit together.
    InvalidConcurrency { part: String },
    /// A schedule part has no positive `every`.
    InvalidSchedule { part: String },
    /// `coordination` or `start_stagger` on a part that is not an agent, or an unknown coordination.
    SwarmNeedsAgent { part: String },
    /// No link, `per`, `acts_for`, `egress` or `border` reaches the part.
    UnreachablePart { part: String },
    /// The document has no part; `part` is the architecture's name.
    EmptyArchitecture { part: String },
    /// A link goes from a part to itself (`link` is its index), or a part's `per` or `acts_for`
    /// names the part itself (`link` is `None`).
    SelfReference { link: Option<usize>, part: String },
    /// A link's `over` names a part that is not a channel; `part` is that part.
    NotAChannel { link: usize, part: String },
    /// A link has the `from`, `to` and `carries` of an earlier link; `part` is its `from`.
    LinkExists { link: usize, part: String },
    /// An agent's `acts_for` names a part that is not a principal.
    ActsForNotPrincipal { part: String, names: String },
    /// A link's `as` names a part that is not a principal; `part` is that part.
    AsNotPrincipal { link: usize, part: String },
    /// A link's `under` names a part that is not an authority, or an authority of kind `budget`
    /// (`budget`); `part` is that part.
    UnderNotAuthority {
        link: usize,
        part: String,
        budget: bool,
    },
    /// A link's grant cannot stand: an `action_class` without `under`, `under` on a link that is
    /// not a `call` from an agent part to a tool part, no action class from the link or the
    /// tool's `category`, an `action_class` that is no tool category or that differs from the
    /// tool's; `part` is the link's `from`.
    LinkGrantInvalid {
        link: usize,
        part: String,
        detail: String,
    },
    /// A part has a call link under an authority and a call link to a tool under none; `part` is
    /// the calling part, `tool` the tool the ungoverned link reaches.
    UngovernedToolCall {
        link: usize,
        part: String,
        tool: String,
    },
    /// A gateway part has no `model_call` link to a model part.
    GatewayWithoutModel { part: String },
    /// A link to a store part carries neither `record` nor `read`; `part` is the link's `from`.
    StoreReachNotRecordOrRead {
        link: usize,
        part: String,
        store: String,
        carries: Option<String>,
    },
    /// A link to, from or over an event channel (a bus) does not carry `event`; `part` is the
    /// link's end that is not the bus (its `from` for a link over the bus).
    BusReachNotEvent {
        link: usize,
        part: String,
        bus: String,
        carries: Option<String>,
    },
    /// A semantic store that makes its own vectors reaches no model part over `model_call`.
    SemanticStoreWithoutModel { part: String },
    /// The sandbox of a part that reaches an external store does not name it in its `egress`;
    /// `part` is the sandbox.
    ExternalStoreNotInEgress {
        part: String,
        store: String,
        reacher: String,
    },
    /// The sandbox of a part that reaches a tool or model part through an endpoint without an
    /// ingress (`via`) does not name the endpoint in its `egress`; `part` is the sandbox.
    ViaNotInEgress {
        part: String,
        endpoint: String,
        caller: String,
        reached: String,
    },
    /// Under the policy `module_link_cycles: refuse`, a cycle of links runs through the borders
    /// of two or more nested modules; `part` is the first of `modules`, `parts` the parts of the
    /// links that form it.
    ModuleLinkCycle {
        part: String,
        modules: Vec<String>,
        parts: Vec<String>,
    },
}

/// The architecture-level policy that refuses a cycle of links through nested modules.
pub const MODULE_LINK_CYCLES: &str = "module_link_cycles";
/// The values of the policy `module_link_cycles`; `allow` is the default.
pub const MODULE_LINK_CYCLES_VALUES: &[&str] = &["allow", "refuse"];

/// The values of `coordination` on an agent part (agentic.architecture.Coordination).
pub const COORDINATIONS: &[&str] = &["orchestrator", "board", "mesh", "none"];
/// The values of `policy` on a trigger part (agentic.trigger.ConcurrencyPolicy).
pub const POLICIES: &[&str] = &["skip", "queue", "parallel"];
/// The values of `distribution` on a channel part (agentic.channel.Distribution).
pub const DISTRIBUTIONS: &[&str] = &["direct", "topic", "queue", "board"];

/// Every rule, in the order the check applies them; each is a gate KPI.
pub const GATE_KPIS: &[&str] = &[
    "unknown_link_parts",
    "unknown_blocks",
    "unknown_carries",
    "setting_unknown",
    "setting_invalid",
    "decision_kind_unknown",
    "endpoint_invalid",
    "per_without_part",
    "acts_for_without_part",
    "egress_without_part",
    "via_without_endpoint",
    "agent_without_model_path",
    "question_without_answerer",
    "review_without_reviewer",
    "border_without_part",
    "trigger_source_not_trigger",
    "trigger_target_not_agent",
    "trigger_without_source",
    "invalid_concurrency",
    "invalid_schedule",
    "swarm_needs_agent",
    "unreachable_parts",
    "empty_architecture",
    "self_reference",
    "not_a_channel",
    "link_exists",
    "acts_for_not_principal",
    "as_not_principal",
    "under_not_authority",
    "link_grant_invalid",
    "ungoverned_tool_call",
    "not_reached_by_principal",
    "gateway_without_model",
    "store_reach_not_record_or_read",
    "bus_reach_not_event",
    "semantic_store_without_model",
    "external_store_not_in_egress",
    "via_not_in_egress",
    "module_link_cycles",
];

impl Refusal {
    pub fn rule(&self) -> &'static str {
        match self {
            Refusal::UnknownLinkPart { .. } => "unknown_link_parts",
            Refusal::UnknownBlock { .. } => "unknown_blocks",
            Refusal::UnknownCarries { .. } => "unknown_carries",
            Refusal::SettingUnknown { .. } => "setting_unknown",
            Refusal::SettingInvalid { .. } => "setting_invalid",
            Refusal::DecisionKindUnknown { .. } => "decision_kind_unknown",
            Refusal::EndpointInvalid { .. } => "endpoint_invalid",
            Refusal::PerWithoutPart { .. } => "per_without_part",
            Refusal::ActsForWithoutPart { .. } => "acts_for_without_part",
            Refusal::EgressWithoutPart { .. } => "egress_without_part",
            Refusal::ViaWithoutEndpoint { .. } => "via_without_endpoint",
            Refusal::AgentWithoutModelPath { .. } => "agent_without_model_path",
            Refusal::QuestionWithoutAnswerer { .. } | Refusal::QuestionNotForwarded { .. } => {
                "question_without_answerer"
            }
            Refusal::NotReachedByPrincipal { .. } => "not_reached_by_principal",
            Refusal::ReviewWithoutReviewer { .. } => "review_without_reviewer",
            Refusal::BorderWithoutPart { .. } => "border_without_part",
            Refusal::TriggerSourceNotTrigger { .. } => "trigger_source_not_trigger",
            Refusal::TriggerTargetNotAgent { .. } => "trigger_target_not_agent",
            Refusal::TriggerWithoutSource { .. } => "trigger_without_source",
            Refusal::InvalidConcurrency { .. } => "invalid_concurrency",
            Refusal::InvalidSchedule { .. } => "invalid_schedule",
            Refusal::SwarmNeedsAgent { .. } => "swarm_needs_agent",
            Refusal::UnreachablePart { .. } => "unreachable_parts",
            Refusal::EmptyArchitecture { .. } => "empty_architecture",
            Refusal::SelfReference { .. } => "self_reference",
            Refusal::NotAChannel { .. } => "not_a_channel",
            Refusal::LinkExists { .. } => "link_exists",
            Refusal::ActsForNotPrincipal { .. } => "acts_for_not_principal",
            Refusal::AsNotPrincipal { .. } => "as_not_principal",
            Refusal::UnderNotAuthority { .. } => "under_not_authority",
            Refusal::LinkGrantInvalid { .. } => "link_grant_invalid",
            Refusal::UngovernedToolCall { .. } => "ungoverned_tool_call",
            Refusal::GatewayWithoutModel { .. } => "gateway_without_model",
            Refusal::StoreReachNotRecordOrRead { .. } => "store_reach_not_record_or_read",
            Refusal::BusReachNotEvent { .. } => "bus_reach_not_event",
            Refusal::SemanticStoreWithoutModel { .. } => "semantic_store_without_model",
            Refusal::ExternalStoreNotInEgress { .. } => "external_store_not_in_egress",
            Refusal::ViaNotInEgress { .. } => "via_not_in_egress",
            Refusal::ModuleLinkCycle { .. } => MODULE_LINK_CYCLES,
        }
    }

    pub fn part(&self) -> &str {
        match self {
            Refusal::UnknownLinkPart { part, .. }
            | Refusal::UnknownBlock { part, .. }
            | Refusal::UnknownCarries { part, .. }
            | Refusal::SettingUnknown { part, .. }
            | Refusal::SettingInvalid { part, .. }
            | Refusal::DecisionKindUnknown { part, .. }
            | Refusal::EndpointInvalid { part, .. }
            | Refusal::PerWithoutPart { part, .. }
            | Refusal::ActsForWithoutPart { part, .. }
            | Refusal::EgressWithoutPart { part, .. }
            | Refusal::ViaWithoutEndpoint { part, .. }
            | Refusal::AgentWithoutModelPath { part }
            | Refusal::QuestionWithoutAnswerer { part, .. }
            | Refusal::QuestionNotForwarded { part, .. }
            | Refusal::NotReachedByPrincipal { part }
            | Refusal::ReviewWithoutReviewer { part, .. }
            | Refusal::BorderWithoutPart { part }
            | Refusal::TriggerSourceNotTrigger { part, .. }
            | Refusal::TriggerTargetNotAgent { part, .. }
            | Refusal::TriggerWithoutSource { part, .. }
            | Refusal::InvalidConcurrency { part }
            | Refusal::InvalidSchedule { part }
            | Refusal::SwarmNeedsAgent { part }
            | Refusal::UnreachablePart { part }
            | Refusal::EmptyArchitecture { part }
            | Refusal::SelfReference { part, .. }
            | Refusal::NotAChannel { part, .. }
            | Refusal::LinkExists { part, .. }
            | Refusal::ActsForNotPrincipal { part, .. }
            | Refusal::AsNotPrincipal { part, .. }
            | Refusal::UnderNotAuthority { part, .. }
            | Refusal::LinkGrantInvalid { part, .. }
            | Refusal::UngovernedToolCall { part, .. }
            | Refusal::GatewayWithoutModel { part }
            | Refusal::StoreReachNotRecordOrRead { part, .. }
            | Refusal::BusReachNotEvent { part, .. }
            | Refusal::SemanticStoreWithoutModel { part }
            | Refusal::ExternalStoreNotInEgress { part, .. }
            | Refusal::ViaNotInEgress { part, .. }
            | Refusal::ModuleLinkCycle { part, .. } => part,
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let detail = match self {
            Refusal::UnknownLinkPart { link, .. } => {
                format!("link {link} names a part that does not exist")
            }
            Refusal::UnknownBlock { block, .. } => format!(
                "block `{block}` is not a part kind of agentic.architecture ({}) nor a block of a pack ({})",
                part_kinds().join(", "),
                pack_blocks().join(", ")
            ),
            Refusal::UnknownCarries { link, carries: c, .. } => format!(
                "link {link} carries `{c}`, which agentic.architecture does not declare ({})",
                carries().join(", ")
            ),
            Refusal::SettingUnknown { block, setting, .. } => format!(
                "setting `{setting}` is not a setting of block `{block}` ({})",
                crate::settings::table().names(block).join(", ")
            ),
            Refusal::SettingInvalid {
                setting,
                value,
                expected,
                ..
            } => format!("setting `{setting}` is {value}, expected {expected}"),
            Refusal::DecisionKindUnknown { kind, declared, .. } => format!(
                "decision kind `{kind}` is not declared under decision_kinds ({})",
                if declared.is_empty() {
                    "none is".to_string()
                } else {
                    format!("declared: {}", declared.join(", "))
                }
            ),
            Refusal::EndpointInvalid { detail, .. } => detail.clone(),
            Refusal::PerWithoutPart { names, .. } => format!("per `{names}` names no part"),
            Refusal::ActsForWithoutPart { names, .. } => {
                format!("acts_for `{names}` names no part")
            }
            Refusal::EgressWithoutPart { names, .. } => {
                format!("egress `{names}` names no part and no endpoint")
            }
            Refusal::ViaWithoutEndpoint {
                names, declared, ..
            } => format!(
                "via `{names}` names no endpoint ({})",
                if declared.is_empty() {
                    "the architecture declares none under endpoints".to_string()
                } else {
                    format!("endpoints: {}", declared.join(", "))
                }
            ),
            Refusal::AgentWithoutModelPath { .. } => {
                "an agent with no model_call path to a model".into()
            }
            Refusal::QuestionWithoutAnswerer { link, .. } => {
                format!("link {link} sends a question to a part that cannot answer")
            }
            Refusal::QuestionNotForwarded { link, .. } => format!(
                "link {link} sends a question to an agent that acts for no principal and forwards questions to no principal"
            ),
            Refusal::NotReachedByPrincipal { .. } => {
                "on the border, and no principal part links to it and no grant link reaches it"
                    .into()
            }
            Refusal::ReviewWithoutReviewer { link, .. } => {
                format!(
                    "link {link} sends a review to a part that is not an agent with role reviewer"
                )
            }
            Refusal::BorderWithoutPart { .. } => "border names a part that does not exist".into(),
            Refusal::TriggerSourceNotTrigger {
                link,
                part,
                time_source: true,
            } => format!(
                "link {link} carries trigger from `{part}`: a time source is read over a read link, not a trigger source; use an `on_schedule` trigger for timed starts"
            ),
            Refusal::TriggerSourceNotTrigger { link, .. } => {
                format!("link {link} carries trigger from a part that is not a trigger or schedule")
            }
            Refusal::TriggerTargetNotAgent { link, .. } => {
                format!("link {link} carries trigger to a part that is not an agent, a runtime or a process")
            }
            Refusal::TriggerWithoutSource { detail, .. } => detail.clone(),
            Refusal::InvalidConcurrency { .. } => {
                "policy is skip, queue or parallel; max_parallel is at least 1, and above 1 only under parallel".into()
            }
            Refusal::InvalidSchedule { .. } => "a schedule needs a positive `every`".into(),
            Refusal::SwarmNeedsAgent { .. } => format!(
                "coordination ({}) and start_stagger belong to an agent part",
                COORDINATIONS.join(", ")
            ),
            Refusal::UnreachablePart { .. } => "nothing links to this part".into(),
            Refusal::EmptyArchitecture { .. } => "an architecture has at least one part".into(),
            Refusal::SelfReference { link: Some(link), .. } => {
                format!("link {link} goes from the part to itself")
            }
            Refusal::SelfReference { link: None, .. } => {
                "per or acts_for names the part itself".into()
            }
            Refusal::NotAChannel { link, .. } => {
                format!("link {link} travels over a part that is not a channel")
            }
            Refusal::LinkExists { link, .. } => {
                format!("link {link} repeats the from, to and carries of an earlier link")
            }
            Refusal::ActsForNotPrincipal { names, .. } => {
                format!("acts_for `{names}` names a part that is not a principal")
            }
            Refusal::AsNotPrincipal { link, part } => {
                format!("link {link} posts as `{part}`, which is not a principal part")
            }
            Refusal::UnderNotAuthority {
                link,
                part,
                budget: false,
            } => format!("link {link} is under `{part}`, which is not an authority part"),
            Refusal::UnderNotAuthority { link, part, .. } => format!(
                "link {link} is under `{part}`, an authority of kind budget, which decides spend, not calls"
            ),
            Refusal::LinkGrantInvalid { detail, .. } => detail.clone(),
            Refusal::UngovernedToolCall { link, part, tool } => format!(
                "link {link} calls tool `{tool}` under no authority, beside calls of `{part}` under one; name the authority that decides it with `under`"
            ),
            Refusal::GatewayWithoutModel { .. } => {
                "a gateway with no model_call link to a model".into()
            }
            Refusal::StoreReachNotRecordOrRead {
                link,
                store,
                carries: c,
                ..
            } => format!(
                "link {link} reaches store `{store}` carrying {}; a part reaches a store only over a record or read link",
                carried(c)
            ),
            Refusal::BusReachNotEvent {
                link,
                bus,
                carries: c,
                ..
            } => format!(
                "link {link} reaches bus `{bus}` carrying {}; a part reaches an event channel only over an event link",
                carried(c)
            ),
            Refusal::SemanticStoreWithoutModel { .. } => {
                "a semantic store that makes its vectors with no model_call path to a model".into()
            }
            Refusal::ExternalStoreNotInEgress { store, reacher, .. } => format!(
                "the egress of the sandbox of `{reacher}` does not name external store `{store}`, which `{reacher}` reaches"
            ),
            Refusal::ViaNotInEgress {
                endpoint,
                caller,
                reached,
                ..
            } => format!(
                "the egress of the sandbox of `{caller}` does not name endpoint `{endpoint}`, through which `{caller}` reaches `{reached}`"
            ),
            Refusal::ModuleLinkCycle { modules, parts, .. } => format!(
                "a cycle of links runs through the borders of modules {} over the parts {}; policies.module_link_cycles is refuse",
                ticked(modules),
                ticked(parts)
            ),
        };
        write!(f, "{}: part `{}`: {detail}", self.rule(), self.part())
    }
}

fn s(v: &Value) -> Option<&str> {
    v.as_str()
}

fn names(v: &Value) -> Vec<&str> {
    match v {
        Value::String(x) => vec![x.as_str()],
        Value::Array(xs) => xs.iter().filter_map(s).collect(),
        _ => Vec::new(),
    }
}

/// The block of part `name`, if the part exists.
pub fn block<'a>(architecture: &'a Value, name: &str) -> Option<&'a str> {
    architecture["parts"]
        .get(name)
        .and_then(|p| p["block"].as_str())
}

/// Whether part `name` is an agent with `role: reviewer`, the only part a `review` link may end at.
pub fn is_reviewer(architecture: &Value, name: &str) -> bool {
    let p = &architecture["parts"][name];
    p["block"] == "agent" && p["role"] == "reviewer"
}

/// The parts reached from `start` over links that carry `carries`, breadth first, `start` excluded.
pub fn reach(architecture: &Value, start: &str, carries: &str) -> Vec<String> {
    let links = architecture["links"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let mut seen = BTreeSet::from([start.to_string()]);
    let mut order = Vec::new();
    let mut queue = VecDeque::from([start.to_string()]);
    while let Some(at) = queue.pop_front() {
        for l in &links {
            if s(&l["carries"]) == Some(carries)
                && s(&l["from"]) == Some(at.as_str())
                && let Some(to) = s(&l["to"])
                && seen.insert(to.to_string())
            {
                order.push(to.to_string());
                queue.push_back(to.to_string());
            }
        }
    }
    order
}

/// The value at a place, or the `value` of an optimization marker there.
pub fn value(v: &Value) -> &Value {
    match v {
        Value::Object(o) if o.contains_key("vary") => o.get("value").unwrap_or(&Value::Null),
        _ => v,
    }
}

/// The distribution of channel part `name` (default `direct`), if the part is a channel.
pub fn distribution<'a>(architecture: &'a Value, name: &str) -> Option<&'a str> {
    let p = &architecture["parts"][name];
    (p["block"] == "channel").then(|| s(value(&p["distribution"])).unwrap_or("direct"))
}

/// Why trigger part `p` cannot fire, or `None` when its kind names a source it can fire on.
fn trigger_source(architecture: &Value, p: &Value) -> Option<String> {
    match s(value(&p["kind"])) {
        Some("on_schedule") => {
            let to = s(value(&p["schedule"])).unwrap_or("");
            (block(architecture, to) != Some("schedule"))
                .then(|| format!("an on_schedule trigger names a schedule part; `{to}` is none"))
        }
        Some("on_message") => {
            let to = s(value(&p["channel"])).unwrap_or("");
            match distribution(architecture, to) {
                Some("topic" | "queue" | "board") => None,
                Some(d) => Some(format!(
                    "an on_message trigger listens on a topic, queue or board; `{to}` is {d}"
                )),
                None => Some(format!(
                    "an on_message trigger names a channel part; `{to}` is none"
                )),
            }
        }
        Some("on_event") => {
            if s(value(&p["event_name"])).is_none_or(str::is_empty) {
                return Some("an on_event trigger names its event_name".to_string());
            }
            let from = s(value(&p["source"]))?;
            block(architecture, from).is_none().then(|| {
                format!("an on_event trigger's source names the part whose events fire it; `{from}` is none")
            })
        }
        other => Some(format!(
            "kind {other:?}, expected on_message, on_schedule or on_event"
        )),
    }
}

/// The settings refusals of the parts: a setting the part's block does not declare, and a value
/// outside its declared type. A marked place is judged by its `value`. A part of a block that is
/// no part kind is left to `unknown_blocks`.
fn settings(architecture: &Value, parts: &serde_json::Map<String, Value>) -> Vec<Refusal> {
    let table = crate::settings::table();
    let mut out = Vec::new();
    for (name, p) in parts {
        let Some(b) = s(&p["block"]).filter(|b| is_part_block(b)) else {
            continue;
        };
        for (key, raw) in p.as_object().into_iter().flatten() {
            if crate::settings::NOT_SETTINGS.contains(&key.as_str()) {
                continue;
            }
            let Some(setting) = table.setting(b, key) else {
                out.push(Refusal::SettingUnknown {
                    part: name.clone(),
                    block: b.to_string(),
                    setting: key.clone(),
                });
                continue;
            };
            // Notes are taken as written: a `vary` key in them marks no place.
            let v = if key == crate::settings::NOTES {
                raw
            } else {
                value(raw)
            };
            if v.is_null() {
                continue;
            }
            let typed = if b == "store" && key == RETENTION {
                retention(v)
            } else {
                setting.ty.accepts(v)
            };
            if let Err(expected) = typed {
                out.push(Refusal::SettingInvalid {
                    part: name.clone(),
                    setting: key.clone(),
                    value: v.to_string(),
                    expected,
                });
            } else if let Some(expected) = beside(b, key, v, p) {
                out.push(Refusal::SettingInvalid {
                    part: name.clone(),
                    setting: key.clone(),
                    value: v.to_string(),
                    expected: expected.to_string(),
                });
            } else if let Some(expected) = shares_reach(architecture, name, &setting.ty.kind, v) {
                out.push(Refusal::SettingInvalid {
                    part: name.clone(),
                    setting: key.clone(),
                    value: v.to_string(),
                    expected,
                });
            }
        }
        // A setting its block requires (a pool's capacity, its claim time limit unless it is a
        // work queue) is named by the part.
        for setting in table.block(b).into_iter().flat_map(|k| &k.settings) {
            if setting.required_of(p) && value(&p[setting.name.as_str()]).is_null() {
                out.push(Refusal::SettingInvalid {
                    part: name.clone(),
                    setting: setting.name.clone(),
                    value: "missing".to_string(),
                    expected: format!(
                        "{}, which the block requires{}",
                        setting.ty.describe(),
                        setting
                            .unless
                            .as_ref()
                            .map_or_else(String::new, |(k, ws)| format!(
                                " unless `{k}` is {}",
                                ws.join(" or ")
                            ))
                    ),
                });
            }
        }
        out.extend(question_default(name, b, p));
        out.extend(question_kind(architecture, name, b, p));
        out.extend(runtime_process(architecture, name, b, p));
        out.extend(process_step_kinds(name, b, p));
    }
    out
}

/// The key of an architecture that names its endpoints: a map from an endpoint's name to
/// `{summary?, ingress?}`. An endpoint without `ingress` is a destination outside the document
/// whose address the binding gives; one with `ingress` is reached over that ingress, dialled in
/// from outside, and has no address.
pub const ENDPOINTS: &str = "endpoints";

/// The keys of an endpoint.
pub const ENDPOINT_KEYS: &[&str] = &["summary", "ingress"];

/// The entry of endpoint `name`, if the document names it under `endpoints`.
pub fn endpoint<'a>(architecture: &'a Value, name: &str) -> Option<&'a Value> {
    architecture[ENDPOINTS].as_object()?.get(name)
}

/// The ingress endpoint `name` is reached over, if it is an endpoint that names one.
pub fn endpoint_ingress<'a>(architecture: &'a Value, name: &str) -> Option<&'a str> {
    endpoint(architecture, name)?["ingress"].as_str()
}

/// The endpoint a tool or model part is reached through (`via`), if it names one the document
/// declares.
pub fn via<'a>(architecture: &'a Value, part: &str) -> Option<&'a str> {
    let p = &architecture["parts"][part];
    if !matches!(p["block"].as_str(), Some("tool" | "model")) {
        return None;
    }
    s(value(&p["via"])).filter(|e| endpoint(architecture, e).is_some())
}

/// The refusals of `endpoints`: the key that is no map; a name that is no destination name
/// ([`crate::deploy::grants::is_name`]) or that a part has; an entry that is no map, a key other
/// than [`ENDPOINT_KEYS`] (an address among them: it is the binding's), a `summary` that is no
/// text, an `ingress` that names no ingress in effect; and a name a nested architecture declares
/// with another entry than the document that nests it (`nested[].endpoints`, kept by
/// `nest::flatten`).
fn endpoint_rules(architecture: &Value, parts: &serde_json::Map<String, Value>) -> Vec<Refusal> {
    use crate::deploy::grants::{NAME_MAX, WORD_MAX, is_name};
    let mut out = Vec::new();
    let invalid = |part: &str, detail: String| Refusal::EndpointInvalid {
        part: part.to_string(),
        detail,
    };
    let map = match &architecture[ENDPOINTS] {
        Value::Null => return out,
        Value::Object(m) => m,
        _ => {
            out.push(invalid(
                ENDPOINTS,
                "`endpoints` maps the name of each endpoint to {summary, ingress}, both optional"
                    .into(),
            ));
            return out;
        }
    };
    let (in_effect, _) = crate::contract::ingress::effective(architecture);
    for (name, e) in map {
        if !is_name(name) {
            out.push(invalid(
                name,
                format!(
                    "the endpoint's name is no destination name (^[a-z][a-z0-9-]*$, at most {NAME_MAX} characters, words between hyphens of at most {WORD_MAX})"
                ),
            ));
        }
        if parts.contains_key(name) {
            out.push(invalid(
                name,
                "a part has the endpoint's name; an endpoint is no part".into(),
            ));
        }
        let Some(o) = e.as_object() else {
            out.push(invalid(
                name,
                format!("the endpoint is {e}, expected a map {{summary, ingress}}, both optional"),
            ));
            continue;
        };
        for k in o.keys().filter(|k| !ENDPOINT_KEYS.contains(&k.as_str())) {
            let why = if crate::deploy::bundle::ADDRESS_KEYS.contains(&k.as_str()) {
                ": an address is the binding's, never the architecture's"
            } else {
                ""
            };
            out.push(invalid(
                name,
                format!("the endpoint has key `{k}`, which is neither summary nor ingress{why}"),
            ));
        }
        if o.get("summary").is_some_and(|x| !x.is_string()) {
            out.push(invalid(name, "the endpoint's `summary` is no text".into()));
        }
        match o.get("ingress") {
            None => {}
            Some(Value::String(i)) if in_effect.contains_key(i) => {}
            Some(i) => {
                let names: Vec<&str> = in_effect.keys().map(String::as_str).collect();
                out.push(invalid(
                    name,
                    format!(
                        "the endpoint's key `ingress` is `{}`, which names no ingress in effect ({})",
                        i.as_str().map_or_else(|| i.to_string(), str::to_string),
                        if names.is_empty() {
                            "none is".to_string()
                        } else {
                            names.join(", ")
                        }
                    ),
                ));
            }
        }
    }
    for e in architecture["nested"].as_array().into_iter().flatten() {
        let module = s(&e["part"]).unwrap_or("");
        for (name, entry) in e[ENDPOINTS].as_object().into_iter().flatten() {
            if map.get(name) != Some(entry) {
                out.push(invalid(
                    name,
                    format!(
                        "the nested architecture `{module}` names the endpoint as {entry}, and the architecture that nests it as {}",
                        map.get(name).unwrap_or(&Value::Null)
                    ),
                ));
            }
        }
    }
    out
}

/// A tool or model part's `via` names an endpoint the document declares.
fn via_rules(architecture: &Value, parts: &serde_json::Map<String, Value>) -> Vec<Refusal> {
    let declared: Vec<String> = architecture[ENDPOINTS]
        .as_object()
        .into_iter()
        .flat_map(|m| m.keys().cloned())
        .collect();
    let mut out = Vec::new();
    for (name, p) in parts {
        if !matches!(s(&p["block"]), Some("tool" | "model")) {
            continue;
        }
        if let Some(v) = s(value(&p["via"]))
            && endpoint(architecture, v).is_none()
        {
            out.push(Refusal::ViaWithoutEndpoint {
                part: name.clone(),
                names: v.to_string(),
                declared: declared.clone(),
            });
        }
    }
    out
}

/// The sandbox of each part that links to a tool or model part reached through an endpoint
/// without an ingress (`via`) names that endpoint in its `egress`, as it names an external store
/// ([`store_rules`]). A caller in no sandbox is not refused; an endpoint reached over an ingress
/// need not be named.
fn via_egress_rules(
    architecture: &Value,
    parts: &serde_json::Map<String, Value>,
    links: &[Value],
) -> Vec<Refusal> {
    let mut reaches: BTreeSet<(&str, &str, &str)> = BTreeSet::new();
    for l in links {
        if let (Some(from), Some(to)) = (s(&l["from"]), s(&l["to"]))
            && let Some(e) = via(architecture, to)
            && endpoint_ingress(architecture, e).is_none()
        {
            reaches.insert((from, to, e));
        }
    }
    let mut out = Vec::new();
    for (sandbox, p) in parts {
        if s(&p["block"]) != Some("sandbox") {
            continue;
        }
        let egress = names(value(&p["egress"]));
        for caller in names(&p["per"]) {
            for (_, reached, e) in reaches.iter().filter(|(f, _, _)| *f == caller) {
                if !egress.contains(e) {
                    out.push(Refusal::ViaNotInEgress {
                        part: sandbox.clone(),
                        endpoint: (*e).to_string(),
                        caller: caller.to_string(),
                        reached: (*reached).to_string(),
                    });
                }
            }
        }
    }
    out
}

/// The grants of the links under an authority: an `action_class` only beside `under`; `under`
/// only on a `call` link from an agent part to a tool part; an action class from the link or the
/// tool's `category`, a tool category, and the tool's when both name one
/// (`link_grant_invalid`, at most one per link); and a part with a call link under an authority
/// has every call link to a tool under one (`ungoverned_tool_call`), as the default deny would
/// refuse every call on the other.
fn grant_rules(architecture: &Value, links: &[Value]) -> Vec<Refusal> {
    let classes: Vec<String> = match crate::settings::table()
        .setting("tool", "category")
        .map(|t| &t.ty.kind)
    {
        Some(crate::settings::Kind::Enum { values, .. }) => values.clone(),
        _ => Vec::new(),
    };
    let mut out = Vec::new();
    for (i, l) in links.iter().enumerate() {
        let from = s(&l["from"]).unwrap_or("");
        let to = s(&l["to"]).unwrap_or("");
        let class = &l["action_class"];
        let detail = match s(&l["under"]) {
            None => (!class.is_null()).then(|| {
                format!(
                    "link {i} names action_class {class} and no authority under `under`; only a link under an authority grants an action class"
                )
            }),
            Some(u) => {
                let governed = s(&l["carries"]) == Some("call")
                    && block(architecture, from) == Some("agent")
                    && block(architecture, to) == Some("tool");
                let category = s(value(&architecture["parts"][to]["category"]));
                if !governed {
                    Some(format!(
                        "link {i} is under `{u}`, and only a call link from an agent part to a tool part is decided by an authority"
                    ))
                } else {
                    match (s(class), category) {
                        _ if !class.is_null() && !s(class).is_some_and(|c| classes.iter().any(|k| k == c)) => {
                            Some(format!(
                                "link {i} names action_class {}, which is no tool category ({})",
                                s(class).map_or_else(|| class.to_string(), |c| format!("`{c}`")),
                                classes.join(", ")
                            ))
                        }
                        (None, None) => Some(format!(
                            "link {i} is under `{u}` and names no action_class, and tool `{to}` names no category to take it from"
                        )),
                        (Some(c), Some(cat)) if c != cat => Some(format!(
                            "link {i} names action_class `{c}`, and tool `{to}` has category `{cat}`"
                        )),
                        _ => None,
                    }
                }
            }
        };
        if let Some(detail) = detail {
            out.push(Refusal::LinkGrantInvalid {
                link: i,
                part: from.to_string(),
                detail,
            });
        }
    }
    let governed: BTreeSet<&str> = links
        .iter()
        .filter(|l| s(&l["under"]).is_some() && s(&l["carries"]) == Some("call"))
        .filter_map(|l| s(&l["from"]))
        .collect();
    for (i, l) in links.iter().enumerate() {
        if let (Some(from), Some(to)) = (s(&l["from"]), s(&l["to"]))
            && s(&l["carries"]) == Some("call")
            && s(&l["under"]).is_none()
            && governed.contains(from)
            && block(architecture, to) == Some("tool")
        {
            out.push(Refusal::UngovernedToolCall {
                link: i,
                part: from.to_string(),
                tool: to.to_string(),
            });
        }
    }
    out
}

/// The key of an architecture that declares its decision kinds: a map from a kind's name to its
/// rules (`no_default`, `answer_until_default`, `recommended_separate`), as the question block's
/// `DecisionKind` holds them.
pub const DECISION_KINDS: &str = "decision_kinds";

/// A question part's `decision_kind` names a kind the architecture declares under
/// `decision_kinds`; a part of a kind with `no_default: true` names no default, as the block
/// refuses a default on such a kind (`DefaultForbiddenForKind`).
fn question_kind(architecture: &Value, name: &str, block: &str, p: &Value) -> Option<Refusal> {
    if block != "question" {
        return None;
    }
    let kind = s(value(&p["decision_kind"]))?;
    let kinds = architecture[DECISION_KINDS].as_object();
    let Some(rules) = kinds.and_then(|k| k.get(kind)) else {
        return Some(Refusal::DecisionKindUnknown {
            part: name.to_string(),
            kind: kind.to_string(),
            declared: kinds.into_iter().flat_map(|k| k.keys().cloned()).collect(),
        });
    };
    let default = value(&p["default"]);
    (rules["no_default"] == true && !default.is_null()).then(|| Refusal::SettingInvalid {
        part: name.to_string(),
        setting: "default".to_string(),
        value: default.to_string(),
        expected: format!("no default: decision kind `{kind}` never takes one (no_default)"),
    })
}

/// A question part names its default and its deadline together or neither, as the block refuses
/// a question with one of them alone (`IncompleteDefault`); without both it never defaults.
fn question_default(name: &str, block: &str, p: &Value) -> Option<Refusal> {
    const PAIR: [&str; 2] = ["default", "default_after"];
    if block != "question" {
        return None;
    }
    let named = PAIR.map(|s| !value(&p[s]).is_null());
    let (lacks, beside) = match named {
        [true, false] => (PAIR[1], PAIR[0]),
        [false, true] => (PAIR[0], PAIR[1]),
        _ => return None,
    };
    let ty = crate::settings::table()
        .setting(block, lacks)?
        .ty
        .describe();
    Some(Refusal::SettingInvalid {
        part: name.to_string(),
        setting: lacks.to_string(),
        value: "missing".to_string(),
        expected: format!("{ty}, which the block requires beside `{beside}`"),
    })
}

/// A runtime's `process` names a process part: the part whose program its runs follow (R155).
fn runtime_process(architecture: &Value, name: &str, block_: &str, p: &Value) -> Option<Refusal> {
    if block_ != "runtime" {
        return None;
    }
    let v = value(&p["process"]);
    let to = s(v)?;
    let b = block(architecture, to);
    (b != Some("process")).then(|| Refusal::SettingInvalid {
        part: name.to_string(),
        setting: "process".to_string(),
        value: v.to_string(),
        expected: match b {
            Some(b) => format!("the name of a process part; `{to}` is a part of block {b}"),
            None => format!("the name of a process part; `{to}` is no part"),
        },
    })
}

/// A process's `agent_steps` and `person_steps` together are at most its `steps` (default 1):
/// the steps neither names are its program steps (R155).
fn process_step_kinds(name: &str, block_: &str, p: &Value) -> Option<Refusal> {
    if block_ != "process" {
        return None;
    }
    let n = |key: &str| num(value(&p[key]));
    let (agent, person) = (n("agent_steps"), n("person_steps"));
    if agent.is_none() && person.is_none() {
        return None;
    }
    let steps = n("steps").unwrap_or(1.0);
    let named = agent.unwrap_or(0.0) + person.unwrap_or(0.0);
    (named > steps).then(|| Refusal::SettingInvalid {
        part: name.to_string(),
        setting: if person.is_some() {
            "person_steps"
        } else {
            "agent_steps"
        }
        .to_string(),
        value: named.to_string(),
        expected: format!(
            "agent_steps and person_steps of at most `steps` ({steps}) together; they name {named}"
        ),
    })
}

/// Why shares `v` of part `name` do not fit the architecture, as `sim run` would refuse them:
/// a key that names no model part the part reaches over `model_call`, or shares that give every
/// model it reaches 0 (an empty map among them).
fn shares_reach(
    architecture: &Value,
    name: &str,
    kind: &crate::settings::Kind,
    v: &Value,
) -> Option<String> {
    let crate::settings::Kind::Shares = kind else {
        return None;
    };
    let shares = v.as_object()?;
    let reached: Vec<String> = reach(architecture, name, "model_call")
        .into_iter()
        .filter(|r| block(architecture, r) == Some("model"))
        .collect();
    let names = || {
        if reached.is_empty() {
            "none".to_string()
        } else {
            reached.join(", ")
        }
    };
    if let Some(k) = shares.keys().find(|k| !reached.contains(k)) {
        return Some(format!(
            "a map from the model parts it reaches over model_call ({}) to shares; `{k}` is none of them",
            names()
        ));
    }
    let total: f64 = shares.values().filter_map(|x| num(value(x))).sum();
    (!reached.is_empty() && total <= 0.0).then(|| {
        format!(
            "a map from the model parts it reaches over model_call ({}) to shares, one above 0",
            names()
        )
    })
}

/// What setting `key` (value `v`) of a part of block `b` needs beside it, when the part lacks
/// it: a runtime's `state_writers` and `state_readers` name writers and readers of its durable
/// state, so they need `durable_state: true` (R109, R158); a store of scope `part` is kept for the part its `per` names;
/// only a semantic store makes or is given vectors; an open-ended grant names no expiry, as the
/// block's grant without `expires_at` is the one that stands until revoked.
fn beside(b: &str, key: &str, v: &Value, p: &Value) -> Option<&'static str> {
    match (b, key) {
        ("runtime", crate::deploy::binding::STATE_WRITERS) => (*value(&p["durable_state"])
            != Value::Bool(true))
        .then_some("writers of durable state, on a part with `durable_state: true`"),
        ("runtime", crate::deploy::binding::STATE_READERS) => (*value(&p["durable_state"])
            != Value::Bool(true))
        .then_some("readers of durable state, on a part with `durable_state: true`"),
        ("store", "scope") => (s(v) == Some("part") && value(&p["per"]).is_null())
            .then_some("`part` on a store with `per` naming the part it is kept for"),
        ("store", "vectors") => (s(value(&p["kind"])) != Some("semantic"))
            .then_some("supplied or made, on a store of kind semantic"),
        ("sandbox", "secrets") => v
            .as_array()
            .is_some_and(|xs| {
                !xs.iter()
                    .all(|x| x.as_str().is_some_and(crate::deploy::grants::is_name))
            })
            .then_some(
                "secret names (^[a-z][a-z0-9-]*$, at most 63 characters, words between hyphens of at most 20)",
            ),
        ("authority", "open_ended") => {
            (*v == Value::Bool(true) && !value(&p["expires_after"]).is_null()).then_some(
                "true on a grant that names no `expires_after`: an open-ended grant has no expiry",
            )
        }
        (crate::nest::BLOCK, "active") => value(&p["handback"]).is_null().then_some(
            "windows of the run, beside a `handback` naming where its tasks go while it is off",
        ),
        (crate::nest::BLOCK, "handback") => value(&p["active"]).is_null().then_some(
            "the part its tasks go to while it is off, beside `active` naming when it works",
        ),
        _ => None,
    }
}

/// The settings of a nested architecture that works only in windows of the run (`active`) and
/// hands its tasks back while it is off (`handback`). A flattened document keeps them in the
/// architecture's entry of `nested` (`nest::flatten`), where they are typed and paired here as
/// [`settings`] does for a part; a part not yet resolved is typed by [`settings`]. Either way the
/// hand-back part is a part of this document outside the nested one, or an address
/// `<part>.<name>` of a nested part not yet resolved (its border is `nest`'s to check).
fn module_rules(architecture: &Value, parts: &serde_json::Map<String, Value>) -> Vec<Refusal> {
    let table = crate::settings::table();
    let block = crate::nest::BLOCK;
    let mut out = Vec::new();
    let flat = architecture["nested"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| Some((s(&e["part"])?, e, true)));
    let unresolved = parts
        .iter()
        .filter(|(_, p)| p["block"] == block)
        .map(|(n, p)| (n.as_str(), p, false));
    for (module, e, typed_here) in flat.chain(unresolved) {
        let invalid = |setting: &str, v: &Value, expected: String| Refusal::SettingInvalid {
            part: module.to_string(),
            setting: setting.to_string(),
            value: v.to_string(),
            expected,
        };
        let mut typed = true;
        for key in crate::nest::WINDOW.iter().filter(|_| typed_here) {
            let v = value(&e[*key]);
            let Some(setting) = table.setting(block, key).filter(|_| !v.is_null()) else {
                continue;
            };
            if let Err(expected) = setting.ty.accepts(v) {
                typed = false;
                out.push(invalid(key, v, expected));
            } else if let Some(expected) = beside(block, key, v, e) {
                out.push(invalid(key, v, expected.to_string()));
            }
        }
        let Some(to) = s(value(&e["handback"])).filter(|_| typed) else {
            continue;
        };
        let inside = to == module || to.starts_with(&format!("{module}."));
        let addressed = to
            .split_once('.')
            .is_some_and(|(head, _)| parts.get(head).is_some_and(|p| p["block"] == block));
        if inside || !(parts.contains_key(to) || addressed) {
            out.push(invalid(
                "handback",
                value(&e["handback"]),
                format!(
                    "a part of the architecture that nests `{module}`, outside `{module}`; `{to}` is none"
                ),
            ));
        }
    }
    out
}

/// The setting of a store part that says how long a record is kept.
const RETENTION: &str = "retention";

/// Whether `v` is a store's retention: a positive duration, `run` or `forever`.
fn retention(v: &Value) -> Result<(), String> {
    let ok = match v {
        Value::String(w) if w == "run" || w == "forever" => true,
        other => num(other).is_some_and(|x| x > 0.0),
    };
    if ok {
        Ok(())
    } else {
        Err("a duration above 0 (`30d`), `run` or `forever`".to_string())
    }
}

/// The value a refused link carries, in words.
fn carried(c: &Option<String>) -> String {
    c.as_ref()
        .map_or_else(|| "no value".to_string(), |c| format!("`{c}`"))
}

/// Whether part `name` is an event bus: a channel of kind `event`.
pub fn is_bus(architecture: &Value, name: &str) -> bool {
    let p = &architecture["parts"][name];
    p["block"] == "channel" && s(value(&p["kind"])) == Some("event")
}

/// `n`, when it names an event bus.
fn bus_at<'a>(architecture: &Value, n: Option<&'a str>) -> Option<&'a str> {
    n.filter(|n| is_bus(architecture, n))
}

/// The rules of store parts and event buses (design/events-and-storage.md E1, E4, E6): a link to
/// a store carries `record` or `read`; a link to, from or over a bus carries `event`; a semantic
/// store that makes its vectors reaches a model over `model_call`; the sandbox (`per` the part)
/// of each part that links to an external store names the store in its `egress`.
fn store_rules(
    architecture: &Value,
    parts: &serde_json::Map<String, Value>,
    links: &[Value],
) -> Vec<Refusal> {
    let mut out = Vec::new();
    let is_store = |n: Option<&str>| n.and_then(|n| block(architecture, n)) == Some("store");
    let carries_of = |l: &Value| s(&l["carries"]).map(str::to_string);
    for (i, l) in links.iter().enumerate() {
        let (from, to) = (s(&l["from"]), s(&l["to"]));
        let c = s(&l["carries"]);
        if is_store(to) && c != Some("record") && c != Some("read") {
            out.push(Refusal::StoreReachNotRecordOrRead {
                link: i,
                part: from.unwrap_or("").to_string(),
                store: to.unwrap_or("").to_string(),
                carries: carries_of(l),
            });
        }
        if c == Some("event") {
            continue;
        }
        let reached = if let Some(bus) = bus_at(architecture, to) {
            Some((from, bus))
        } else if let Some(bus) = bus_at(architecture, from) {
            Some((to, bus))
        } else {
            bus_at(architecture, s(&l["over"])).map(|bus| (from, bus))
        };
        if let Some((part, bus)) = reached {
            out.push(Refusal::BusReachNotEvent {
                link: i,
                part: part.unwrap_or("").to_string(),
                bus: bus.to_string(),
                carries: carries_of(l),
            });
        }
    }
    for (name, p) in parts {
        if s(&p["block"]) == Some("store")
            && s(value(&p["kind"])) == Some("semantic")
            && s(value(&p["vectors"])) == Some("made")
            && !reach(architecture, name, "model_call")
                .iter()
                .any(|r| block(architecture, r) == Some("model"))
        {
            out.push(Refusal::SemanticStoreWithoutModel { part: name.clone() });
        }
    }
    let external = |n: &str| {
        let p = &parts[n];
        p["block"] == "store" && s(value(&p["scope"])) == Some("external")
    };
    let mut reaches: BTreeSet<(&str, &str)> = BTreeSet::new();
    for l in links {
        if let (Some(from), Some(to)) = (s(&l["from"]), s(&l["to"]))
            && parts.contains_key(to)
            && external(to)
        {
            reaches.insert((from, to));
        }
    }
    for (sandbox, p) in parts {
        if s(&p["block"]) != Some("sandbox") {
            continue;
        }
        let egress = names(value(&p["egress"]));
        for reacher in names(&p["per"]) {
            for (_, store) in reaches.iter().filter(|(f, _)| *f == reacher) {
                if !egress.contains(store) {
                    out.push(Refusal::ExternalStoreNotInEgress {
                        part: sandbox.clone(),
                        store: (*store).to_string(),
                        reacher: reacher.to_string(),
                    });
                }
            }
        }
    }
    out
}

pub fn check(architecture: &Value) -> Vec<Refusal> {
    // The rules of triggers, channels and coordination read the one spelling of each enum
    // setting, also for a caller that hands in the document as written (agenticstudio).
    let canonical = crate::settings::canonical(architecture);
    let architecture = &canonical;
    let empty = serde_json::Map::new();
    let parts = architecture["parts"].as_object().unwrap_or(&empty);
    let known = |n: &str| parts.contains_key(n);
    let links = architecture["links"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    let mut referenced: BTreeSet<&str> = BTreeSet::new();

    for (i, l) in links.iter().enumerate() {
        for key in LINK_PART_KEYS {
            if let Some(n) = s(&l[key]) {
                referenced.insert(n);
                if !known(n) {
                    out.push(Refusal::UnknownLinkPart {
                        link: i,
                        part: n.to_string(),
                    });
                }
            }
        }
    }
    for (name, p) in parts {
        if let Some(b) = s(&p["block"])
            && !is_part_block(b)
        {
            out.push(Refusal::UnknownBlock {
                part: name.clone(),
                block: b.to_string(),
            });
        }
    }
    // A link that reaches a part of a pack block carries what the pack names: the core's
    // vocabulary holds only the links between parts of the core.
    let of_pack = |part: Option<&str>| {
        part.and_then(|n| parts.get(n))
            .and_then(|p| s(&p["block"]))
            .is_some_and(|b| pack_blocks().iter().any(|k| k == b))
    };
    for (i, l) in links.iter().enumerate() {
        if let Some(c) = s(&l["carries"])
            && !carries().iter().any(|k| k == c)
            && !of_pack(s(&l["from"]))
            && !of_pack(s(&l["to"]))
        {
            out.push(Refusal::UnknownCarries {
                link: i,
                part: s(&l["from"]).unwrap_or("").to_string(),
                carries: c.to_string(),
            });
        }
    }
    out.extend(settings(architecture, parts));
    out.extend(endpoint_rules(architecture, parts));
    out.extend(module_rules(architecture, parts));
    for (key, make) in [
        (
            "per",
            (|part, names| Refusal::PerWithoutPart { part, names })
                as fn(String, String) -> Refusal,
        ),
        ("acts_for", |part, names| Refusal::ActsForWithoutPart {
            part,
            names,
        }),
        ("egress", |part, names| Refusal::EgressWithoutPart {
            part,
            names,
        }),
    ] {
        for (name, p) in parts {
            for n in names(&p[key]) {
                referenced.insert(n);
                // A sandbox's egress names an endpoint as well as a part.
                let is_endpoint = key == "egress" && endpoint(architecture, n).is_some();
                if !known(n) && !is_endpoint {
                    out.push(make(name.clone(), n.to_string()));
                }
            }
        }
    }
    out.extend(via_rules(architecture, parts));
    for (name, p) in parts {
        if s(&p["block"]) == Some("agent")
            && !reach(architecture, name, "model_call")
                .iter()
                .any(|r| block(architecture, r) == Some("model"))
        {
            out.push(Refusal::AgentWithoutModelPath { part: name.clone() });
        }
    }
    for (i, l) in links.iter().enumerate() {
        if s(&l["carries"]) == Some("question")
            && let Some(to) = s(&l["to"])
            && let Some(b) = block(architecture, to)
            && b != "principal"
            && b != "agent"
        {
            out.push(Refusal::QuestionWithoutAnswerer {
                link: i,
                part: to.to_string(),
            });
        }
        if s(&l["carries"]) == Some("review")
            && let Some(to) = s(&l["to"])
            && known(to)
            && !is_reviewer(architecture, to)
        {
            out.push(Refusal::ReviewWithoutReviewer {
                link: i,
                part: to.to_string(),
            });
        }
    }
    for (i, l) in links.iter().enumerate() {
        if s(&l["carries"]) != Some("trigger") {
            continue;
        }
        if let Some(from) = s(&l["from"])
            && let Some(b) = block(architecture, from)
            && b != "trigger"
            && b != "schedule"
        {
            out.push(Refusal::TriggerSourceNotTrigger {
                link: i,
                part: from.to_string(),
                time_source: b == "time_source",
            });
        }
        if let Some(to) = s(&l["to"])
            && let Some(b) = block(architecture, to)
            && b != "agent"
            && b != "runtime"
            && b != "process"
        {
            out.push(Refusal::TriggerTargetNotAgent {
                link: i,
                part: to.to_string(),
            });
        }
    }
    for (name, p) in parts {
        match s(&p["block"]) {
            Some("trigger") => {
                for key in ["schedule", "channel", "source"] {
                    if let Some(n) = s(value(&p[key])) {
                        referenced.insert(n);
                    }
                }
                if let Some(detail) = trigger_source(architecture, p) {
                    out.push(Refusal::TriggerWithoutSource {
                        part: name.clone(),
                        detail,
                    });
                }
                let policy = s(value(&p["policy"])).unwrap_or("skip");
                let max = match value(&p["max_parallel"]) {
                    Value::Null => Some(1.0),
                    v => v.as_f64(),
                };
                let fits = POLICIES.contains(&policy)
                    && max.is_some_and(|m| m >= 1.0 && m.fract() == 0.0)
                    && (policy == "parallel" || max == Some(1.0));
                if !fits {
                    out.push(Refusal::InvalidConcurrency { part: name.clone() });
                }
            }
            Some("schedule") if !num(value(&p["every"])).is_some_and(|e| e > 0.0) => {
                out.push(Refusal::InvalidSchedule { part: name.clone() });
            }
            // A runtime reaches the process its runs follow.
            Some("runtime") => {
                if let Some(n) = s(value(&p["process"])) {
                    referenced.insert(n);
                }
            }
            _ => {}
        }
        let coordination = value(&p["coordination"]);
        let stagger = value(&p["start_stagger"]);
        let swarm = !coordination.is_null() || !stagger.is_null();
        let agent = s(&p["block"]) == Some("agent");
        let known =
            coordination.is_null() || s(coordination).is_some_and(|c| COORDINATIONS.contains(&c));
        let stagger_ok = stagger.is_null() || num(stagger).is_some_and(|x| x >= 0.0);
        if swarm && !(agent && known && stagger_ok) {
            out.push(Refusal::SwarmNeedsAgent { part: name.clone() });
        }
    }
    // The border parts of a flattened nested architecture are its interface: reached from outside
    // whether or not this document links to them.
    for n in architecture["nested"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|e| names(&e["border"]))
    {
        referenced.insert(n);
    }
    for n in names(&architecture["border"]) {
        referenced.insert(n);
        if !known(n) {
            out.push(Refusal::BorderWithoutPart {
                part: n.to_string(),
            });
        }
    }
    // The audience of an ingress is reached from outside, through the ingress.
    for ingress in architecture["ingress"].as_object().into_iter().flatten() {
        if let Some(n) = s(&ingress.1["audience"]) {
            referenced.insert(n);
        }
    }
    for (name, p) in parts {
        if !referenced.contains(name.as_str()) && p.get("per").is_none() {
            out.push(Refusal::UnreachablePart { part: name.clone() });
        }
    }
    out.extend(block_rules(architecture, parts, &links));
    out.extend(store_rules(architecture, parts, &links));
    out.extend(via_egress_rules(architecture, parts, &links));
    out.extend(module_link_cycles(architecture, &links));
    out
}

/// The keys of a link that name a part.
pub const LINK_PART_KEYS: [&str; 5] = ["from", "to", "over", "as", "under"];

/// The refusals of the architecture block (blocks/9-composition/architecture.yaml) that a
/// document can write and the rules above do not name: each carries the name of the block's
/// error, in the order the block's commands meet them (parts, acts-for, links, border, commit). A
/// name that is no part is left to the `*_without_part` and `unknown_link_parts` rules.
fn block_rules(
    architecture: &Value,
    parts: &serde_json::Map<String, Value>,
    links: &[Value],
) -> Vec<Refusal> {
    let mut out = Vec::new();
    if parts.is_empty() {
        out.push(Refusal::EmptyArchitecture {
            part: s(&architecture["architecture"])
                .unwrap_or("architecture")
                .to_string(),
        });
    }
    out.extend(acts_for_rules(architecture, parts));
    out.extend(link_rules(architecture, links));
    out.extend(grant_rules(architecture, links));
    out.extend(principal_rules(architecture, parts, links));
    for (name, p) in parts {
        let to_model = links.iter().any(|l| {
            s(&l["from"]) == Some(name.as_str())
                && s(&l["carries"]) == Some("model_call")
                && s(&l["to"]).and_then(|t| block(architecture, t)) == Some("model")
        });
        if s(&p["block"]) == Some("gateway") && !to_model {
            out.push(Refusal::GatewayWithoutModel { part: name.clone() });
        }
    }
    out
}

/// `SetBorder` and the question guard of `CommitRevision`, which hold only in an architecture that
/// has a principal part (one with none is made to be nested: the architecture that nests it links
/// to its border and forwards its questions). `NotReachedByPrincipal`: a part of `border` that no
/// principal part links to and no `grant` link reaches (an authority part holds a principal's
/// grant). `QuestionWithoutAnswerer`: a `question` link to an agent that acts for no principal and
/// has no `question` link of its own to a principal part, as the simulator forwards a question an
/// agent cannot answer. The border parts of a nested document are its interface and not checked.
fn principal_rules(
    architecture: &Value,
    parts: &serde_json::Map<String, Value>,
    links: &[Value],
) -> Vec<Refusal> {
    let mut out = Vec::new();
    let is_principal =
        |n: Option<&str>| n.and_then(|n| block(architecture, n)) == Some("principal");
    if !parts.keys().any(|n| is_principal(Some(n))) {
        return out;
    }
    for n in names(&architecture["border"]) {
        let reached = links.iter().any(|l| {
            s(&l["to"]) == Some(n)
                && (is_principal(s(&l["from"])) || s(&l["carries"]) == Some("grant"))
        });
        if parts.contains_key(n) && !reached {
            out.push(Refusal::NotReachedByPrincipal {
                part: n.to_string(),
            });
        }
    }
    for (i, l) in links.iter().enumerate() {
        let Some(to) = s(&l["to"]) else { continue };
        if s(&l["carries"]) != Some("question") || block(architecture, to) != Some("agent") {
            continue;
        }
        let acts_for = !value(&parts[to]["acts_for"]).is_null();
        let forwards = links.iter().any(|f| {
            s(&f["from"]) == Some(to)
                && s(&f["carries"]) == Some("question")
                && is_principal(s(&f["to"]))
        });
        if !acts_for && !forwards {
            out.push(Refusal::QuestionNotForwarded {
                link: i,
                part: to.to_string(),
            });
        }
    }
    out
}

/// `SetPer` and `SetActsFor` of the block: a `per` or `acts_for` naming the part itself; then an
/// agent's `acts_for` naming a part that is no principal. `acts_for` on a part that is no agent
/// (the block's `ActsForNeedsAgent`) is `setting_unknown`: `blocks/settings.yaml` declares it
/// on agents only.
fn acts_for_rules(architecture: &Value, parts: &serde_json::Map<String, Value>) -> Vec<Refusal> {
    let mut out = Vec::new();
    for (name, p) in parts {
        let own = |key: &str| names(&p[key]).contains(&name.as_str());
        if own("per") || own("acts_for") {
            out.push(Refusal::SelfReference {
                link: None,
                part: name.clone(),
            });
        }
        if s(&p["block"]) != Some("agent") {
            continue;
        }
        for n in names(&p["acts_for"]).into_iter().filter(|n| n != name) {
            if block(architecture, n).is_some_and(|b| b != "principal") {
                out.push(Refusal::ActsForNotPrincipal {
                    part: name.clone(),
                    names: n.to_string(),
                });
            }
        }
    }
    out
}

/// `AddLink` of the block for each link: a link from a part to itself, over a part that is no
/// channel, posting `as` a part that is no principal, `under` a part that is no authority (or an
/// authority of kind `budget`, which decides spend and is `sim check`'s alone: an authority's kind
/// is a setting), or repeating the `from`, `to` and `carries` of an earlier link.
fn link_rules(architecture: &Value, links: &[Value]) -> Vec<Refusal> {
    let mut out = Vec::new();
    let end = |l: &Value, k: &str| s(&l[k]).map(str::to_string);
    for (i, l) in links.iter().enumerate() {
        let from = end(l, "from");
        if from.is_some() && from == end(l, "to") {
            out.push(Refusal::SelfReference {
                link: Some(i),
                part: from.clone().unwrap_or_default(),
            });
        }
        if let Some(over) = s(&l["over"])
            && block(architecture, over).is_some_and(|b| b != "channel")
        {
            out.push(Refusal::NotAChannel {
                link: i,
                part: over.to_string(),
            });
        }
        if let Some(r#as) = s(&l["as"])
            && block(architecture, r#as).is_some_and(|b| b != "principal")
        {
            out.push(Refusal::AsNotPrincipal {
                link: i,
                part: r#as.to_string(),
            });
        }
        if let Some(under) = s(&l["under"])
            && let Some(b) = block(architecture, under)
        {
            let budget = b == "authority"
                && s(value(&architecture["parts"][under]["kind"])) == Some("budget");
            if b != "authority" || budget {
                out.push(Refusal::UnderNotAuthority {
                    link: i,
                    part: under.to_string(),
                    budget,
                });
            }
        }
        let key = |l: &Value| (end(l, "from"), end(l, "to"), end(l, "carries"));
        if links[..i].iter().any(|e| key(e) == key(l)) {
            out.push(Refusal::LinkExists {
                link: i,
                part: from.unwrap_or_default(),
            });
        }
    }
    out
}

/// The rule of a display group of the `view:` key that names a part its document does not have.
/// It is no gate KPI: the key is presentation only, so it changes no simulation result.
pub const VIEW_GROUP_UNKNOWN_PART: &str = "view_group_unknown_part";

/// A display group of the `view:` key naming a part its document does not have. A group names
/// the parts of its own document, as the derived UI places them: a nested architecture part by
/// its name, not the flattened parts inside it; the key of a nested document names that
/// document's parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewGroupRefusal {
    /// The path of the nested architecture part whose document holds the key; empty for the
    /// document checked.
    pub document: String,
    pub group: String,
    /// The index of the name in the group's `parts`.
    pub index: usize,
    pub part: String,
}

impl fmt::Display for ViewGroupRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (of, at) = if self.document.is_empty() {
            ("the document".to_string(), String::new())
        } else {
            (
                format!("the nested architecture `{}`", self.document),
                format!("{}/", self.document),
            )
        };
        write!(
            f,
            "{VIEW_GROUP_UNKNOWN_PART}: group `{}`: names `{}`, which is no part of {of} ({at}view/groups/{}/parts/{})",
            self.group, self.part, self.group, self.index
        )
    }
}

/// Every name in a display group of the `view:` key of `doc` (as [`crate::nest::load`] resolves
/// it, nested documents under their parts) and of its nested documents that names no part of its
/// own document. A key of another shape is left to `agenticspec ui derive`.
pub fn view_groups(doc: &Value) -> Vec<ViewGroupRefusal> {
    let mut out = Vec::new();
    view_groups_at(doc, "", &mut out);
    out
}

fn view_groups_at(doc: &Value, document: &str, out: &mut Vec<ViewGroupRefusal>) {
    let empty = serde_json::Map::new();
    let parts = doc["parts"].as_object().unwrap_or(&empty);
    for (i, g) in doc["view"]["groups"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        let group = s(&g["name"]).map_or_else(|| i.to_string(), str::to_string);
        for (index, n) in g["parts"].as_array().into_iter().flatten().enumerate() {
            if let Some(n) = s(n)
                && !parts.contains_key(n)
            {
                out.push(ViewGroupRefusal {
                    document: document.to_string(),
                    group: group.clone(),
                    index,
                    part: n.to_string(),
                });
            }
        }
    }
    for (name, p) in parts {
        if p["block"] == crate::nest::BLOCK && p[crate::nest::INNER].is_object() {
            let path = if document.is_empty() {
                name.clone()
            } else {
                format!("{document}.{name}")
            };
            view_groups_at(&p[crate::nest::INNER], &path, out);
        }
    }
}

/// The rule of an `on_event` trigger whose event no block declares and the simulation does not
/// emit.
pub const EVENT_UNKNOWN: &str = "event_unknown";

/// The rules of `sim check` on the event and the condition of a trigger. They are no gate KPIs:
/// a run refuses the same triggers when it builds the simulation, so they change no result.
pub const TRIGGER_RULES: &[&str] = &[
    EVENT_UNKNOWN,
    crate::sim::condition::OP_UNSUPPORTED,
    crate::sim::condition::CONDITION_UNMODELLED,
    crate::sim::condition::SHARE_INVALID,
    crate::sim::condition::SHARE_UNUSED,
];

/// A refusal of the event or the condition of a trigger part, by one of [`TRIGGER_RULES`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggerRefusal {
    pub rule: &'static str,
    pub part: String,
    pub detail: String,
}

impl fmt::Display for TriggerRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: part `{}`: {}", self.rule, self.part, self.detail)
    }
}

/// Whether a block of the system built into the crate (`unavailable::SOURCES`: the core and the
/// packs) declares the event `name`.
fn declared_event(name: &str) -> bool {
    let named = format!("name: {name}");
    crate::unavailable::SOURCES
        .iter()
        .filter(|(_, text)| text.contains(&named))
        .filter_map(|(_, text)| serde_yaml_ng::from_str::<Value>(text).ok())
        .any(|doc| {
            doc["events"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|e| e["name"] == name)
        })
}

/// The refusals of the triggers of `architecture` (flattened) by [`TRIGGER_RULES`]: an
/// `on_event` trigger's `event_name` that the simulation does not emit (`events::TABLE`) and no
/// block declares, and a `condition` or `condition_share` the simulator cannot evaluate
/// (`sim::condition::refusals`).
pub fn trigger_conditions(architecture: &Value) -> Vec<TriggerRefusal> {
    let mut out = Vec::new();
    for (name, p) in architecture["parts"].as_object().into_iter().flatten() {
        if s(&p["block"]) != Some("trigger") {
            continue;
        }
        if s(value(&p["kind"])) == Some("on_event")
            && let Some(e) = s(value(&p["event_name"])).filter(|e| !e.is_empty())
            && crate::events::trigger_kind(e).is_none()
            && !declared_event(e)
        {
            let emitted: Vec<&str> = crate::events::triggers().map(|(n, _)| n).collect();
            out.push(TriggerRefusal {
                rule: EVENT_UNKNOWN,
                part: name.clone(),
                detail: format!(
                    "event_name `{e}` is no event of the blocks, and not one the simulation emits ({})",
                    emitted.join(", ")
                ),
            });
        }
        let refused =
            crate::sim::condition::refusals(value(&p["condition"]), value(&p["condition_share"]));
        for (rule, detail) in refused {
            out.push(TriggerRefusal {
                rule,
                part: name.clone(),
                detail,
            });
        }
    }
    out
}

fn ticked(names: &[String]) -> String {
    let ticked: Vec<String> = names.iter().map(|n| format!("`{n}`")).collect();
    ticked.join(", ")
}

/// The policy `module_link_cycles` of a flattened document: a value other than `allow` or
/// `refuse` is refused; under `refuse`, each strongly connected set of parts over the links
/// (`from` to `to`) that crosses the borders of two or more nested modules is one refusal. A
/// set crosses the border of module `m` (an entry of `nested`, its parts named `m.<inner part>`)
/// when it holds a part of `m` and a part outside `m`, so a cycle among the parts of one module
/// and the parts around it is accepted.
fn module_link_cycles(architecture: &Value, links: &[Value]) -> Vec<Refusal> {
    let policy = value(&architecture["policies"][MODULE_LINK_CYCLES]);
    match policy {
        Value::Null => return Vec::new(),
        Value::String(p) if p == "allow" => return Vec::new(),
        Value::String(p) if p == "refuse" => {}
        other => {
            return vec![Refusal::SettingInvalid {
                part: "policies".into(),
                setting: MODULE_LINK_CYCLES.into(),
                value: other.to_string(),
                expected: MODULE_LINK_CYCLES_VALUES.join(" or "),
            }];
        }
    }
    let modules: BTreeSet<&str> = architecture["nested"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| s(&e["part"]))
        .collect();
    if modules.len() < 2 {
        return Vec::new();
    }
    let parts: BTreeSet<&str> = architecture["parts"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(n, _)| n.as_str())
        .collect();
    let mut next: std::collections::BTreeMap<&str, BTreeSet<&str>> =
        std::collections::BTreeMap::new();
    for l in links {
        if let (Some(from), Some(to)) = (s(&l["from"]), s(&l["to"]))
            && from != to
            && parts.contains(from)
            && parts.contains(to)
        {
            next.entry(from).or_default().insert(to);
        }
    }
    let reach = |start: &str| -> BTreeSet<&str> {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut queue: VecDeque<&str> = next.get(start).into_iter().flatten().copied().collect();
        while let Some(n) = queue.pop_front() {
            if seen.insert(n) {
                queue.extend(next.get(n).into_iter().flatten().copied());
            }
        }
        seen
    };
    let reaches: std::collections::BTreeMap<&str, BTreeSet<&str>> =
        parts.iter().map(|p| (*p, reach(p))).collect();
    let inside = |m: &str, p: &str| p.strip_prefix(m).is_some_and(|r| r.starts_with('.'));
    let mut placed: BTreeSet<&str> = BTreeSet::new();
    let mut out = Vec::new();
    for p in &parts {
        if placed.contains(p) || !reaches[p].contains(p) {
            continue;
        }
        let set: Vec<&str> = reaches[p]
            .iter()
            .copied()
            .filter(|q| reaches[q].contains(p))
            .collect();
        placed.extend(set.iter().copied());
        let crossed: Vec<String> = modules
            .iter()
            .filter(|m| set.iter().any(|q| inside(m, q)) && set.iter().any(|q| !inside(m, q)))
            .map(|m| (*m).to_string())
            .collect();
        if crossed.len() >= 2 {
            out.push(Refusal::ModuleLinkCycle {
                part: crossed[0].clone(),
                modules: crossed,
                parts: set.iter().map(|q| (*q).to_string()).collect(),
            });
        }
    }
    out
}

/// The gate KPIs of an architecture: the count of refusals per rule, every rule present.
pub fn gate_counts(architecture: &Value) -> Vec<(&'static str, f64)> {
    let refusals = check(architecture);
    GATE_KPIS
        .iter()
        .map(|g| {
            (
                *g,
                refusals.iter().filter(|r| r.rule() == *g).count() as f64,
            )
        })
        .collect()
}
