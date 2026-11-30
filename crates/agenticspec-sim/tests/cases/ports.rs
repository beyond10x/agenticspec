//! `agenticspec sim ports`: the classification of commands and events, the derived ports, the
//! committed `blocks/ports.json`, its digest check and the comparison with an expected list.

use super::common::{repo_root, scratch};
use agenticspec_sim::cli::{self, PortsOptions};
use agenticspec_sim::contract::ports::{
    self, Class, Expected, Kind, Port, PortsFile, compare, derive,
};
use agenticspec_sim::contract::protocol::Protocol;
use serde_json::Value;
use std::path::Path;

fn small() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/ports/small.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn a_command_a_binding_invokes_is_internal_and_the_deployers_is_configuration() {
    let d = derive(&small()).unwrap();
    assert_eq!(d.commands["small.job.Start"], Class::Internal);
    assert_eq!(d.commands["small.registry.Retire"], Class::Configuration);
    assert_eq!(d.commands["small.job.Finish"], Class::Entry);
    assert_eq!(d.commands["small.ask.Answer"], Class::Entry);
    assert!(d.events["small.job.Requested"], "consumed by the binding");
    assert!(!d.events["small.job.Started"], "an exit");
}

#[test]
fn an_exit_that_waits_on_an_entry_is_an_outbound_port() {
    let d = derive(&small()).unwrap();
    let job = d.ports.iter().find(|p| p.name == "job.job").unwrap();
    assert_eq!(job.kind, Kind::Outbound);
    assert_eq!(job.block, "job");
    assert_eq!(job.intent_event.as_deref(), Some("small.job.Started"));
    assert_eq!(job.waiting_state.as_deref(), Some("small.job.Job.Started"));
    assert_eq!(job.reports, ["small.job.Finish", "small.job.RecordStep"]);
    assert_eq!(job.protocol.to_string(), "Start RecordStep* Finish");
}

#[test]
fn a_wait_a_principal_ends_is_a_principal_port() {
    let d = derive(&small()).unwrap();
    let q = d.ports.iter().find(|p| p.name == "ask.question").unwrap();
    assert_eq!(q.kind, Kind::Principal);
    assert_eq!(q.protocol.to_string(), "Ask Answer");
}

#[test]
fn a_state_only_the_deployer_moves_on_is_configuration_and_no_port() {
    let d = derive(&small()).unwrap();
    let names: Vec<&str> = d
        .ports
        .iter()
        .filter(|p| p.kind != Kind::Interface)
        .map(|p| p.name.as_str())
        .collect();
    assert_eq!(names, ["ask.question", "job.job"]);
}

/// The five ports of the runtime UI interface (R124-R127): name and protocol, as the catalogue
/// writes them.
const INTERFACE: [(&str, &str); 5] = [
    (
        "architecture.actions",
        "ReadActions (ActionSet | NoActionSet | Unauthenticated)",
    ),
    (
        "architecture.command",
        "IssueCommand (Accepted | NotFound | Refused | Unauthenticated)",
    ),
    (
        "architecture.describe",
        "Describe (Description | Unauthenticated)",
    ),
    (
        "architecture.feed",
        "ResumeAfter (CursorExpired | Deliver* | Unauthenticated) | Subscribe (Deliver* | Unauthenticated)",
    ),
    (
        "architecture.read",
        "ReadView (NotFound | Rows | Unauthenticated | ViewNotServed)",
    ),
];

fn assert_interface(ports: &[Port]) {
    let got: Vec<(&str, String)> = ports
        .iter()
        .filter(|p| p.kind == Kind::Interface)
        .map(|p| (p.name.as_str(), p.protocol.to_string()))
        .collect();
    let want: Vec<(&str, String)> = INTERFACE
        .iter()
        .map(|(n, p)| (*n, (*p).to_owned()))
        .collect();
    assert_eq!(got, want);
    for p in ports.iter().filter(|p| p.kind == Kind::Interface) {
        assert_eq!(p.block, "architecture", "{}", p.name);
        assert_eq!(p.intent_event, None, "{}", p.name);
        assert_eq!(p.waiting_state, None, "{}", p.name);
        let answers: Vec<String> = p
            .protocol
            .names()
            .difference(&p.protocol.first())
            .cloned()
            .collect();
        assert_eq!(
            p.reports, answers,
            "{}: the reports are its answers",
            p.name
        );
        assert!(
            p.reports.iter().any(|r| r == "Unauthenticated"),
            "{}: authentication is part of every protocol",
            p.name
        );
    }
}

#[test]
fn the_derivation_appends_the_ports_of_the_runtime_ui_interface() {
    let d = derive(&small()).unwrap();
    assert_interface(&d.ports);
    let names: Vec<&str> = d.ports.iter().map(|p| p.name.as_str()).collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted, "the ports stay in the order of their names");
}

#[test]
fn the_committed_ports_carry_the_runtime_ui_interface_as_five_interface_ports() {
    let file = committed();
    let read = file.port("architecture.read").unwrap();
    assert_eq!(read.kind, Kind::Interface);
    assert_eq!(
        read.protocol.to_string(),
        "ReadView (NotFound | Rows | Unauthenticated | ViewNotServed)"
    );
    assert_eq!(
        read.reports,
        ["NotFound", "Rows", "Unauthenticated", "ViewNotServed"]
    );
    assert_interface(&file.ports);
    assert_eq!(file.ports.len(), 46);
}

/// An event the runtime publishes on an event channel waits until one subscription of a queue
/// takes it or the runtime drops it past the retention: an Outbound port of the channel block.
#[test]
fn the_committed_ports_carry_the_event_post_of_an_event_channel() {
    let file = committed();
    let post = file.port("channel.event-post").unwrap();
    assert_eq!(post.kind, Kind::Outbound);
    assert_eq!(
        post.protocol.to_string(),
        "PublishEvent (ExpireEvent | TakeEvent ExpireEvent?)?"
    );
    assert_eq!(
        post.reports,
        ["agentic.channel.ExpireEvent", "agentic.channel.TakeEvent"]
    );
}

/// Money reserved before a paid step waits in Reserved until the meter books or releases it: an
/// Outbound port of the authority block, opened by the reservation.
#[test]
fn the_committed_ports_carry_the_reservation_of_a_budget() {
    let file = committed();
    let reservation = file.port("authority.reservation").unwrap();
    assert_eq!(reservation.kind, Kind::Outbound);
    assert_eq!(
        reservation.protocol.to_string(),
        "ReserveSpend (BookReservation | ReleaseReservation)"
    );
    assert_eq!(
        reservation.reports,
        [
            "agentic.authority.BookReservation",
            "agentic.authority.ReleaseReservation"
        ]
    );
}

/// An answer of an Interface port is a wire name, never a command of the blocks: no command
/// takes the role of a report from it and no actor's `may:` names it, under its own name or
/// qualified in the domain of its block.
#[test]
fn no_answer_of_an_interface_port_is_a_command_of_the_blocks() {
    let file = committed();
    let commands: Vec<&String> = file
        .surface
        .domains
        .values()
        .flat_map(|d| d.commands.keys())
        .collect();
    let mut checked = 0;
    for p in file.ports.iter().filter(|p| p.kind == Kind::Interface) {
        for r in &p.reports {
            checked += 1;
            assert!(!r.contains('.'), "{}: {r} is qualified", p.name);
            let qualified = format!("agentic.{}.{r}", p.block);
            assert!(
                commands
                    .iter()
                    .all(|c| c.rsplit('.').next() != Some(r.as_str())),
                "{}: {r} is the name of a command of the blocks",
                p.name
            );
            for (actor, may) in &file.surface.actors {
                assert!(
                    !may.iter().any(|c| c == r || *c == qualified),
                    "{}: {actor} may {r}",
                    p.name
                );
            }
        }
    }
    assert!(checked >= 15, "{checked} answers checked");
}

/// The digest of the ports covers the table of the Interface ports: a file derived with another
/// table fails the check, which names the task that derives it again.
#[test]
fn the_check_refuses_a_file_derived_with_another_interface_table() {
    let root = repo_root();
    let blocks = root.join("blocks");
    let file = committed();
    assert_eq!(
        ports::sources_digest_with(&blocks, &file.ess, ports::INTERFACE).unwrap(),
        file.sources_sha256,
        "the committed file is derived with the table of the code"
    );
    let mut table = ports::INTERFACE.to_vec();
    table[0] = ports::Interface {
        name: table[0].name,
        protocol: "ReadActions (ActionSet | Unauthenticated)",
    };
    let other = ports::sources_digest_with(&blocks, &file.ess, &table).unwrap();
    assert_ne!(other, file.sources_sha256);
    let text = std::fs::read_to_string(root.join("blocks/ports.json"))
        .unwrap()
        .replace(&file.sources_sha256, &other);
    let stale = scratch("ports-interface-table").join("ports.json");
    std::fs::write(&stale, text).unwrap();
    let err = cli::ports(
        &PortsOptions {
            blocks: Some(&blocks),
            check: Some(&stale),
            ..PortsOptions::default()
        },
        &mut Vec::new(),
    )
    .unwrap_err();
    assert_eq!(err.code, "ports_stale");
    assert!(err.detail.contains("task ports:generate"), "{}", err.detail);
}

#[test]
fn a_binding_that_moves_the_waiting_entity_takes_the_wait_away() {
    let mut ir = small();
    ir["bindings"]["finish-job"] =
        serde_json::json!({ "event": "small.job.Started", "command": "small.job.Finish" });
    let d = derive(&ir).unwrap();
    assert!(d.ports.iter().all(|p| p.name != "job.job"), "{:?}", d.ports);
}

#[test]
fn a_clock_reading_attachment_is_refused_rather_than_missed() {
    let mut ir = small();
    ir["types"] = serde_json::json!({ "small.job.Reading": { "body": { "reading": {} } } });
    let refusals = derive(&ir).unwrap_err();
    assert!(refusals[0].contains("clock-reading"), "{refusals:?}");
}

#[test]
fn a_protocol_prints_parses_and_matches_its_traces() {
    let p = Protocol::parse("SendMessage (MarkLost | MarkDelivered MarkRead?)").unwrap();
    assert_eq!(
        p.to_string(),
        "SendMessage (MarkDelivered MarkRead? | MarkLost)"
    );
    assert_eq!(Protocol::parse(&p.to_string()).unwrap(), p);
    assert!(p.accepts(&["SendMessage", "MarkLost"]).unwrap());
    assert!(p.accepts(&["SendMessage", "MarkDelivered"]).unwrap());
    assert!(!p.accepts(&["SendMessage"]).unwrap());
    assert!(!p.accepts(&["MarkLost"]).unwrap());
    let e = Protocol::parse("Ask (Answer | )").unwrap_err();
    assert!(e.contains("offset 14"), "{e}");
    let e = Protocol::parse("Ask (Answer").unwrap_err();
    assert!(e.contains("expected `)` at offset 11"), "{e}");
}

fn committed() -> PortsFile {
    PortsFile::load(&repo_root().join("blocks/ports.json")).unwrap()
}

/// `ess --version` through a dispatcher of another release prints the dispatcher's line, then the
/// line of the release the pin selects. The ports name the release that ran, so the committed file
/// and its digest are the same on every host, CI's included (no dispatcher there).
#[test]
fn the_ess_version_is_the_release_that_runs_not_the_dispatcher() {
    assert_eq!(
        ports::release_line("ess 0.99.14\ness 0.99.19\n"),
        "ess 0.99.19"
    );
    assert_eq!(ports::release_line("ess 0.99.19\n"), "ess 0.99.19");
    assert_eq!(ports::release_line("ess 0.99.19"), "ess 0.99.19");
}

/// The committed ports were derived with the release the root `ess-inputs.yaml` pins.
#[test]
fn the_committed_ports_name_the_release_the_root_pins() {
    let inputs = std::fs::read_to_string(repo_root().join("ess-inputs.yaml")).unwrap();
    let pin = inputs
        .lines()
        .find_map(|l| l.strip_prefix("requires: "))
        .expect("the root ess-inputs.yaml has a requires line");
    assert_eq!(committed().ess, pin);
}

#[test]
fn the_committed_ports_hold_the_model_port() {
    let file = committed();
    let model = file
        .ports
        .iter()
        .find(|p| {
            p.block == "model"
                && p.intent_event.as_deref() == Some("agentic.model.InferenceStarted")
        })
        .unwrap();
    assert_eq!(model.kind, Kind::Outbound);
    assert_eq!(
        model.waiting_state.as_deref(),
        Some("agentic.model.Inference.Started")
    );
    assert_eq!(model.reports, ["agentic.model.FinishInference"]);
    assert_eq!(model.protocol.to_string(), "StartInference FinishInference");
}

#[test]
fn no_committed_port_reports_a_configuration_command() {
    for p in committed().ports {
        for c in ["RegisterPrincipal", "DefineAgent", "DefineKpi"] {
            assert!(
                p.reports.iter().all(|r| !r.ends_with(&format!(".{c}"))),
                "{} reports {c}",
                p.name
            );
        }
    }
}

#[test]
fn every_committed_protocol_names_only_its_own_commands() {
    for p in committed().ports {
        let own: std::collections::BTreeSet<String> = p
            .reports
            .iter()
            .map(|r| r.rsplit('.').next().unwrap().to_owned())
            .chain(p.protocol.first())
            .collect();
        assert!(
            p.protocol.names().is_subset(&own),
            "{}: {}",
            p.name,
            p.protocol
        );
        p.protocol.compile().unwrap();
    }
}

#[test]
fn the_check_passes_on_the_committed_file_without_ess() {
    let root = repo_root();
    let checked = cli::ports(
        &PortsOptions {
            blocks: Some(&root.join("blocks")),
            check: Some(&root.join("blocks/ports.json")),
            ..PortsOptions::default()
        },
        &mut Vec::new(),
    )
    .unwrap();
    assert_eq!(checked["written"], false);
    assert_eq!(
        checked["ports"].as_u64(),
        Some(committed().ports.len() as u64)
    );
}

#[test]
fn the_check_refuses_a_file_whose_blocks_changed_and_names_the_task() {
    let root = repo_root();
    let dir = scratch("ports-stale");
    let blocks = dir.join("blocks");
    for file in ports::sources(&root.join("blocks")).unwrap() {
        let to = blocks.join(&file);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(root.join("blocks").join(&file), &to).unwrap();
    }
    let options = PortsOptions {
        blocks: Some(&blocks),
        check: Some(&root.join("blocks/ports.json")),
        ..PortsOptions::default()
    };
    cli::ports(&options, &mut Vec::new()).unwrap();
    let model = blocks.join("2-intelligence/model.yaml");
    let text = std::fs::read_to_string(&model).unwrap();
    std::fs::write(&model, format!("{text}\n# changed\n")).unwrap();
    let err = cli::ports(&options, &mut Vec::new()).unwrap_err();
    assert_eq!(err.code, "ports_stale");
    assert!(err.detail.contains("task ports:generate"), "{}", err.detail);
}

fn port(name: &str, block: &str, protocol: &str) -> Port {
    let protocol = Protocol::parse(protocol).unwrap();
    let first = protocol.first();
    Port {
        name: name.into(),
        block: block.into(),
        kind: Kind::Outbound,
        intent_event: None,
        waiting_state: None,
        reports: protocol
            .names()
            .difference(&first)
            .map(|c| format!("agentic.{block}.{c}"))
            .collect(),
        protocol,
    }
}

fn row(name: &str, block: &str, protocol: &str) -> Expected {
    Expected {
        port: name.into(),
        block: block.into(),
        kind: None,
        protocol: Protocol::parse(protocol).unwrap(),
    }
}

#[test]
fn the_comparison_names_each_difference_and_nothing_else() {
    let derived = [
        port("model.inference", "model", "StartInference FinishInference"),
        port(
            "channel.message",
            "channel",
            "SendMessage (MarkDelivered MarkRead | MarkLost)",
        ),
        port("work.task", "work", "CreateTask CompleteTask"),
    ];
    let expected = [
        row("model.infer", "model", "StartInference FinishInference"),
        row(
            "channel.deliver",
            "channel",
            "SendMessage (MarkDelivered MarkRead? | MarkLost)",
        ),
        row("clock.fire", "trigger", "FireTrigger SkipFiring"),
    ];
    let lines = compare(&derived, &expected);
    assert_eq!(
        lines,
        [
            "protocol channel.deliver -> channel.message: expected `SendMessage (MarkDelivered MarkRead? | MarkLost)`, derived `SendMessage (MarkDelivered MarkRead | MarkLost)`",
            "missing clock.fire: no derived port has any of its commands (FireTrigger, SkipFiring)",
            "extra work.task (Outbound): `CreateTask CompleteTask`",
        ]
    );
    assert!(compare(&derived[..1], &expected[..1]).is_empty());
}

#[test]
fn the_expected_list_is_the_designs_fifteen_rows_and_the_five_interface_rows() {
    let rows = ports::load_expected(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/ports-expected.yaml"),
    )
    .unwrap();
    assert_eq!(rows.len(), 20);
    assert_eq!(rows[0].port, "model.infer");
    assert_eq!(rows[14].port, "pool.lease");
    let interface: Vec<(&str, String)> = rows[15..]
        .iter()
        .map(|r| {
            assert_eq!(r.kind, Some(Kind::Interface), "{}", r.port);
            assert_eq!(r.block, "architecture", "{}", r.port);
            (r.port.as_str(), r.protocol.to_string())
        })
        .collect();
    let want: Vec<(&str, String)> = INTERFACE
        .iter()
        .map(|(n, p)| (*n, (*p).to_owned()))
        .collect();
    assert_eq!(interface, want);
}

#[test]
fn a_terminal_state_with_a_way_out_ends_the_protocol_or_goes_on() {
    let mut ir = small();
    let job = &mut ir["entities"]["small.job.Job"]["lifecycle"];
    job["states"] = serde_json::json!(["Archived", "Done", "Started"]);
    job["terminal"] = serde_json::json!(["Archived", "Done"]);
    ir["commands"]["small.job.Archive"] = serde_json::json!({
        "input": [],
        "outcomes": [{ "name": "archived", "condition": { "kind": "otherwise" },
            "subject": { "entity": "small.job.Job", "effect": "moves",
                         "transition": { "name": "archive", "from": ["Done"], "to": "Archived" } },
            "emits": [], "error": null }]
    });
    let d = derive(&ir).unwrap();
    let job = d.ports.iter().find(|p| p.name == "job.job").unwrap();
    assert_eq!(
        job.protocol.to_string(),
        "Start RecordStep* Finish Archive?"
    );
}

#[test]
fn every_binding_of_the_blocks_is_compiled_and_its_command_is_no_entry() {
    let components = std::fs::read_to_string(repo_root().join("blocks/components.yaml")).unwrap();
    let ids: Vec<&str> = components
        .lines()
        .filter_map(|l| l.strip_prefix("  - id: "))
        .map(str::trim)
        .collect();
    assert_eq!(ids.len(), 5, "{ids:?}");
    let file = committed();
    let bound: Vec<&str> = file.bindings.keys().map(String::as_str).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(
        bound, sorted,
        "the compiled bindings are those of blocks/components.yaml"
    );
    // The derivation classifies a command a binding invokes as internal (the first test of this
    // file); the file records which commands those are.
    assert_eq!(
        file.bindings["start-inference-on-admitted-call"],
        "agentic.model.StartInference"
    );
    assert_eq!(
        file.bindings["delete-record-on-approval"],
        "agentic.store.DeleteRecord"
    );
}

#[test]
fn the_committed_channel_ports_may_rest_delivered_and_posted() {
    let file = committed();
    let message = file.port("channel.message").unwrap();
    assert_eq!(
        message.protocol.to_string(),
        "SendMessage (MarkDelivered (MarkRead | MarkReadInTurn)? | MarkLost)"
    );
    let post = file.port("channel.post").unwrap();
    assert_eq!(post.protocol.to_string(), "PostMessage TakePost?");
}

/// A decision recorded Allow or Deny is final: only an ApprovalRequired one waits for an approval
/// (ApproveDecision and RejectDecision refuse the others, DecisionNotAwaiting). So the report
/// that ends the wait is optional in the port's protocol.
#[test]
fn the_committed_decision_port_ends_without_a_report_when_nothing_needs_approval() {
    let file = committed();
    let decision = file.port("authority.decision").unwrap();
    assert_eq!(
        decision.protocol.to_string(),
        "(DecideRequest | DenyRequest) (ApproveDecision | RejectDecision)?"
    );
    assert!(
        decision.protocol.accepts(&["DenyRequest"]).unwrap(),
        "a Deny stays Recorded and is final"
    );
    assert!(decision.protocol.accepts(&["DecideRequest"]).unwrap());
    assert!(
        decision
            .protocol
            .accepts(&["DecideRequest", "ApproveDecision"])
            .unwrap()
    );
}

/// A schedule ticks only while Enabled (AdvanceSchedule refuses the others), so the port of the
/// schedule waits in Enabled and its protocol starts at the command that enables it.
#[test]
fn the_committed_schedule_port_waits_in_enabled() {
    let file = committed();
    let schedule = file.port("trigger.schedule").unwrap();
    assert_eq!(
        schedule.waiting_state.as_deref(),
        Some("agentic.trigger.Schedule.Enabled")
    );
    assert_eq!(
        schedule.intent_event.as_deref(),
        Some("agentic.trigger.ScheduleEnabled")
    );
    assert_eq!(
        schedule.protocol.to_string(),
        "EnableSchedule AdvanceSchedule*"
    );
    assert!(!schedule.protocol.names().contains("CreateSchedule"));
}

/// The ports of one entity name one intent event, so every command that records a waiting
/// firing emits it first: a queued firing emits TriggerFired, then FiringQueued.
#[test]
fn the_committed_firing_port_names_the_event_of_every_firing_that_waits() {
    let file = committed();
    let firing = file.port("trigger.firing").unwrap();
    assert_eq!(
        firing.intent_event.as_deref(),
        Some("agentic.trigger.TriggerFired")
    );
    assert_eq!(
        firing.waiting_state.as_deref(),
        Some("agentic.trigger.Firing.Fired")
    );
    let blocks =
        std::fs::read_to_string(repo_root().join("blocks/7-collaboration/trigger.yaml")).unwrap();
    for outcome in ["queued", "skipped"] {
        let at = blocks
            .find(&format!("      - name: {outcome}\n        when_related:"))
            .unwrap();
        let emits = blocks[at..]
            .lines()
            .find(|l| l.trim_start().starts_with("emits:"))
            .unwrap();
        assert!(
            emits.contains("[agentic.trigger.TriggerFired, "),
            "{outcome}: {emits}"
        );
    }
}

/// A waiting state a row may leave without a report is named in a table of the derivation; the
/// wait ends there or goes on.
#[test]
fn a_state_named_as_ending_without_a_report_makes_the_last_report_optional() {
    let d = ports::derive_with(&small(), &[("small.job.Job", "Started")]).unwrap();
    let job = d.ports.iter().find(|p| p.name == "job.job").unwrap();
    assert_eq!(job.protocol.to_string(), "Start RecordStep* Finish?");
}

#[test]
fn a_state_named_as_ending_without_a_report_that_does_not_wait_is_refused() {
    let refusals = ports::derive_with(&small(), &[("small.job.Job", "Done")]).unwrap_err();
    assert!(
        refusals
            .iter()
            .any(|r| r.contains("small.job.Job") && r.contains("Done") && r.contains("waits")),
        "{refusals:?}"
    );
}

/// The small system with a job the world requests: `Request` creates it Pending, and only the
/// binding's `Start` moves it on, into the wait for `Finish`.
fn small_with_pending_job() -> Value {
    let mut ir = small();
    ir["entities"]["small.job.Job"]["lifecycle"] = serde_json::json!({ "states": ["Done", "Pending", "Started"], "initial": "Pending", "terminal": ["Done"] });
    ir["commands"]["small.job.Request"]["outcomes"][0]["subject"] =
        serde_json::json!({ "entity": "small.job.Job", "effect": "creates" });
    ir["commands"]["small.job.Start"]["outcomes"][0]["subject"] = serde_json::json!({
        "entity": "small.job.Job", "effect": "moves",
        "transition": { "name": "start", "from": ["Pending"], "to": "Started" }
    });
    ir
}

#[test]
fn a_state_only_a_binding_moves_into_a_wait_starts_the_port_with_the_worlds_command() {
    let d = derive(&small_with_pending_job()).unwrap();
    let job = d.ports.iter().find(|p| p.name == "job.job").unwrap();
    assert_eq!(job.protocol.to_string(), "Request Start RecordStep* Finish");
    assert_eq!(job.intent_event.as_deref(), Some("small.job.Requested"));
    assert_eq!(job.waiting_state.as_deref(), Some("small.job.Job.Pending"));
    assert_eq!(d.commands["small.job.Start"], Class::Internal);
    assert_eq!(
        d.surface.role("small.job.Request"),
        Some(ports::Role::Intent)
    );
    assert_eq!(
        d.surface.role("small.job.Start"),
        Some(ports::Role::Internal)
    );
}

#[test]
fn a_state_a_binding_moves_into_no_wait_is_no_port() {
    let mut ir = small_with_pending_job();
    ir["bindings"]["finish-job"] =
        serde_json::json!({ "event": "small.job.Started", "command": "small.job.Finish" });
    let d = derive(&ir).unwrap();
    assert!(d.ports.iter().all(|p| p.name != "job.job"), "{:?}", d.ports);
}

#[test]
fn a_use_an_actor_records_makes_a_state_only_the_deployer_ends_wait() {
    let mut ir = small();
    ir["entities"]["small.registry.Usage"] = serde_json::json!({
        "identity": { "type_ref": { "kind": "declared", "name": "small.registry.UsageId" } },
        "lifecycle": { "states": ["Recorded"], "initial": "Recorded", "terminal": ["Recorded"] }
    });
    ir["commands"]["small.registry.Use"] = serde_json::json!({
        "input": [{ "name": "entry_id", "type_ref": { "kind": "declared", "name": "small.registry.EntryId" } }],
        "outcomes": [
            { "name": "retired", "condition": { "kind": "related", "entity": "small.registry.Entry",
                                                "test": { "holds": { "predicate": "state == Retired" } } },
              "subject": null, "emits": [], "error": "small.registry.EntryRetired" },
            { "name": "used", "condition": { "kind": "otherwise" },
              "subject": { "entity": "small.registry.Usage", "effect": "creates" },
              "emits": ["small.registry.Used"], "error": null }
        ]
    });
    // A record no actor issues (a part of an architecture, a measurement) makes no wait.
    let d = derive(&ir).unwrap();
    assert!(
        d.ports.iter().all(|p| p.name != "registry.entry"),
        "{:?}",
        d.ports
    );
    ir["actors"]["small.registry.User"] = serde_json::json!({ "may": ["small.registry.Use"] });
    let d = derive(&ir).unwrap();
    let entry = d.ports.iter().find(|p| p.name == "registry.entry").unwrap();
    assert_eq!(entry.protocol.to_string(), "Register Use*");
    assert_eq!(entry.reports, ["small.registry.Use"]);
    assert_eq!(
        d.surface.role("small.registry.Use"),
        Some(ports::Role::Report)
    );
}

#[test]
fn the_committed_tool_call_port_starts_with_the_request() {
    let file = committed();
    let call = file.port("harness.tool-call").unwrap();
    assert_eq!(
        call.waiting_state.as_deref(),
        Some("agentic.harness.ToolCall.Requested")
    );
    assert_eq!(
        call.intent_event.as_deref(),
        Some("agentic.harness.ToolCallRequested")
    );
    assert_eq!(
        call.protocol.first(),
        std::collections::BTreeSet::from(["RequestToolCall".to_owned()])
    );
    assert!(
        call.protocol
            .accepts(&["RequestToolCall", "DecideToolCall", "CompleteToolCall"])
            .unwrap(),
        "{}",
        call.protocol
    );
    assert_eq!(
        file.surface.role("agentic.harness.RequestToolCall"),
        Some(ports::Role::Intent)
    );
}

#[test]
fn no_actor_decides_a_tool_call_but_through_the_authority() {
    // Design: a tool call with no grant is refused. A call is decided only by the bindings of the
    // authority's decision, approval and rejection, never by an actor straight.
    let file = committed();
    let deciders: Vec<&String> = file
        .surface
        .actors
        .iter()
        .filter(|(_, may)| may.iter().any(|c| c == "agentic.harness.DecideToolCall"))
        .map(|(a, _)| a)
        .collect();
    assert!(deciders.is_empty(), "{deciders:?}");
    assert_eq!(
        file.surface.role("agentic.harness.DecideToolCall"),
        Some(ports::Role::Internal)
    );
}

#[test]
fn no_actor_deletes_a_record_but_through_the_authority() {
    // Design (events and storage, E5): deleting a record that has not expired needs an approval.
    // A record is deleted only by the binding of the authority's approval of a request to delete
    // it, never by an actor straight.
    let file = committed();
    let deleters: Vec<&String> = file
        .surface
        .actors
        .iter()
        .filter(|(_, may)| may.iter().any(|c| c == "agentic.store.DeleteRecord"))
        .map(|(a, _)| a)
        .collect();
    assert!(deleters.is_empty(), "{deleters:?}");
    assert_eq!(
        file.surface.role("agentic.store.DeleteRecord"),
        Some(ports::Role::Internal)
    );
}

#[test]
fn a_present_record_waits_for_its_expiry_beside_an_approved_delete() {
    // A state that a binding may leave (an approved delete) and the world may leave (the store's
    // clock expires the record) still waits on the world: the expiry stays a report of the port,
    // and the conversation may end in the state, since the binding ends it from outside.
    let file = committed();
    let record = file.port("store.record").unwrap();
    assert!(
        record
            .reports
            .iter()
            .any(|r| r == "agentic.store.ExpireRecord"),
        "{:?}",
        record.reports
    );
    assert!(
        !record
            .reports
            .iter()
            .any(|r| r == "agentic.store.DeleteRecord"),
        "{:?}",
        record.reports
    );
    for run in [
        &["PutRecord", "ConfirmPut", "ExpireRecord"][..],
        &["PutRecord", "ConfirmPut"][..],
        &["ReviseRecord", "FailPut"][..],
    ] {
        assert!(
            record.protocol.accepts(run).unwrap(),
            "{run:?} in {}",
            record.protocol
        );
    }
    assert_eq!(
        file.surface.role("agentic.store.ExpireRecord"),
        Some(ports::Role::Report)
    );
}

#[test]
fn the_committed_revision_port_reports_each_use_by_the_runtime() {
    let file = committed();
    let revision = file.port("agent.revision").unwrap();
    assert_eq!(
        revision.protocol.to_string(),
        "PublishRevision UseRevision*"
    );
    assert_eq!(revision.reports, ["agentic.agent.UseRevision"]);
    assert_eq!(
        file.surface.role("agentic.agent.UseRevision"),
        Some(ports::Role::Report)
    );
    assert!(
        file.surface.actors["agentic.runtime.Host"]
            .iter()
            .any(|c| c == "agentic.agent.UseRevision"),
        "{:?}",
        file.surface.actors["agentic.runtime.Host"]
    );
}
