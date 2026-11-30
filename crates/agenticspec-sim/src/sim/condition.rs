//! The condition of an `on_event` trigger (`agentic.trigger.Condition`) in a run: a comparison on
//! a field the simulated events carry (`events::CARRIED`) is evaluated on the event; a comparison
//! on any other field holds in the declared share `condition_share` of the events, drawn from a
//! stream of the trigger's own.

use crate::doc::num;
use crate::events;
use crate::rng::Rng;
use crate::settings::{self, Comparison, Condition, Op};
use serde_json::Value;

/// Mixed into the seed for the streams of the draws under a `condition_share`, one per trigger,
/// so they share no numbers with the stream of a task of the same number.
const CONDITIONS: u64 = 0xC0D1_7104_C0D1_7104;

/// The rules `sim check` refuses a trigger's condition and share by.
pub const OP_UNSUPPORTED: &str = "op_unsupported";
pub const CONDITION_UNMODELLED: &str = "condition_unmodelled";
pub const SHARE_INVALID: &str = "share_invalid";
pub const SHARE_UNUSED: &str = "share_unused";

/// A trigger's condition as the simulator evaluates it.
#[derive(Debug, Clone)]
pub(super) struct Rule {
    condition: Condition,
    /// The share of the matched events on which the comparisons the events do not carry hold.
    share: Option<f64>,
}

/// Whether the simulated events carry the field of `c`.
fn carried(c: &Comparison) -> bool {
    events::carried(&c.field).is_some()
}

/// Every refusal of a trigger's `condition` and `condition_share` (their values as written, a
/// marked place's value), `(rule, detail)`. A condition that is no condition is left to
/// `setting_invalid`.
pub fn refusals(condition: &Value, share: &Value) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    if !share.is_null() && !num(share).is_some_and(|s| (0.0..=1.0).contains(&s)) {
        out.push((
            SHARE_INVALID,
            format!("condition_share {share} is no share from 0 to 1"),
        ));
    }
    let c = match condition {
        Value::Null => None,
        v => match settings::condition(v) {
            Ok(c) => Some(c),
            Err(_) => return out,
        },
    };
    for x in c.iter().flat_map(Condition::comparisons) {
        if let Some(f) = events::carried(&x.field)
            && !f.ops.contains(&x.op.word())
        {
            out.push((
                OP_UNSUPPORTED,
                format!(
                    "the simulator compares `{}` by {}, not by {}",
                    f.field,
                    f.ops.join(", "),
                    x.op.word()
                ),
            ));
        }
    }
    let uncarried: Vec<&str> = c
        .iter()
        .flat_map(Condition::comparisons)
        .filter(|x| !carried(x))
        .map(|x| x.field.as_str())
        .collect();
    let fields: Vec<&str> = events::CARRIED.iter().map(|f| f.field).collect();
    match (uncarried.first(), share.is_null()) {
        (Some(f), true) => out.push((
            CONDITION_UNMODELLED,
            format!(
                "the simulated events carry {} only; a comparison on `{f}` needs a condition_share",
                fields.join(", ")
            ),
        )),
        (None, false) => out.push((
            SHARE_UNUSED,
            "condition_share beside no comparison on a field the simulated events do not carry"
                .to_string(),
        )),
        _ => {}
    }
    out
}

impl Rule {
    /// The rule of trigger part `name` (`p`), none without a condition; refused as `sim check`
    /// refuses it.
    pub(super) fn of(name: &str, p: &Value) -> Result<Option<Rule>, String> {
        let condition = super::setting(p, "condition");
        let share = super::setting(p, "condition_share");
        if let Some((rule, detail)) = refusals(condition, share).into_iter().next() {
            return Err(format!("part `{name}`: {rule}: {detail}"));
        }
        if condition.is_null() {
            return Ok(None);
        }
        let condition =
            settings::condition(condition).map_err(|e| format!("part `{name}`: condition: {e}"))?;
        Ok(Some(Rule {
            condition,
            share: num(share),
        }))
    }
}

/// The stream of the draws of trigger `index` under `seed`: only for a trigger with a share, so
/// a run whose triggers declare none draws what it drew before.
pub(super) fn draws(rule: Option<&Rule>, seed: u64, index: usize) -> Option<Rng> {
    rule.and_then(|r| r.share)
        .map(|_| Rng::stream(seed ^ CONDITIONS, index as u64))
}

/// A comparison on the event at `part`: `None` when the event does not carry its field.
fn holds_at(c: &Comparison, part: &str) -> Option<bool> {
    if c.field != "part" {
        return None;
    }
    let v = c.value.as_deref();
    Some(match c.op {
        Op::Equal => v == Some(part),
        Op::NotEqual => v != Some(part),
        Op::Defined => true,
        _ => false,
    })
}

/// Whether the condition of a trigger lets an event at `part` fire it: always without a
/// condition. The comparisons on carried fields decide first; where the comparisons on other
/// fields would decide (one of `all`, or `any` with no carried comparison holding), one draw
/// under the share decides for them.
pub(super) fn holds(rule: Option<&Rule>, part: &str, draws: &mut Option<Rng>) -> bool {
    let Some(r) = rule else {
        return true;
    };
    let mut draw = false;
    for c in &r.condition.all {
        match holds_at(c, part) {
            Some(false) => return false,
            Some(true) => {}
            None => draw = true,
        }
    }
    if !r.condition.any.is_empty() {
        let results: Vec<Option<bool>> =
            r.condition.any.iter().map(|c| holds_at(c, part)).collect();
        if !results.contains(&Some(true)) {
            if !results.contains(&None) {
                return false;
            }
            draw = true;
        }
    }
    if !draw {
        return true;
    }
    match (draws.as_mut(), r.share) {
        (Some(rng), Some(s)) => rng.chance(s),
        _ => false,
    }
}
