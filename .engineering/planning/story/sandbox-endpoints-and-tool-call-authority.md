---
format: aep.planning-md/3
id: story:sandbox-endpoints-and-tool-call-authority
kind: story
status: draft
title: Sandbox egress to named endpoints, its secret, and an authority over each tool call
relations:
- decomposes: epic:architecture-deployment
- depends_on: story:ess-pin-and-synthesis-time
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: inferred
  path: architectures/projections
- confidence: inferred
  path: blocks/9-composition/architecture.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/ports.json
- confidence: inferred
  path: blocks/scenarios/architecture
- confidence: inferred
  path: blocks/settings.yaml
- confidence: inferred
  path: bundles
- confidence: inferred
  path: crates/agenticspec-docs/src/arch.rs
- confidence: inferred
  path: crates/agenticspec-patch/src/lib.rs
- confidence: inferred
  path: crates/agenticspec-patch/tests
- confidence: inferred
  path: crates/agenticspec-sim/src/best.rs
- confidence: inferred
  path: crates/agenticspec-sim/src/check.rs
- confidence: inferred
  path: crates/agenticspec-sim/src/contract/derive.rs
- confidence: inferred
  path: crates/agenticspec-sim/src/contract/mod.rs
- confidence: inferred
  path: crates/agenticspec-sim/src/contract/trace.rs
- confidence: inferred
  path: crates/agenticspec-sim/src/deploy/grants.rs
- confidence: inferred
  path: crates/agenticspec-sim/src/deploy/packing.rs
- confidence: inferred
  path: crates/agenticspec-sim/src/nest.rs
- confidence: inferred
  path: crates/agenticspec-sim/src/settings.rs
- confidence: inferred
  path: crates/agenticspec-sim/src/whole.rs
- confidence: inferred
  path: crates/agenticspec-sim/tests/cases
- confidence: inferred
  path: crates/agenticstudio/src/generated/architecture
- confidence: inferred
  path: design/building-blocks.md
- confidence: inferred
  path: docs/architectures
- confidence: inferred
  path: docs/blocks
- confidence: inferred
  path: docs/catalog
- confidence: inferred
  path: docs/contract.md
- confidence: inferred
  path: docs/deployment.md
- confidence: inferred
  path: docs/fields
- confidence: inferred
  path: docs/kpis-catalogue.md
- confidence: inferred
  path: kpis/catalogue.yaml
- confidence: inferred
  path: ui/operator/built
- confidence: inferred
  path: ui/views
- confidence: inferred
  path: website/src/generated
- confidence: inferred
  path: website/static
revision: 2
---
## Problem

A consumer's request, read against main 667cf629. The consumer's architecture has a sandbox part
(`box: {block: sandbox, isolation: process, per: <agent>}`) whose only egress is two named
endpoints, a bridge and a model gateway, whose addresses the deployment binding supplies. A
launcher outside the sandbox dials the agent's ingress, and tool calls return on that stream, so the
tools have no egress of their own. The sandbox holds one secret, a bridge token. One authority part
decides every tool call of the agent, each tool with its own effect and action class, everything
else denied. The consumer's owner declined making the endpoints parts (tools as external parts
behind the bridge, a gateway part).

### Gap 1: egress to endpoints that are not parts, and the sandbox's secret

- `sandbox.egress` is a list of parts: `{name: egress, type: part, list: true, narrows: all}`
  (`blocks/settings.yaml:113`). The type takes any non-empty text
  (`crates/agenticspec-sim/src/settings.rs:703-709`); `sim check` refuses a name that is no part
  as `egress_without_part` (`crates/agenticspec-sim/src/check.rs:109-110`, the loop at
  `:1059-1082`; `design/building-blocks.md:298`; `kpis/catalogue.yaml:986-995`). So
  `egress: [bridge, model-gateway]` is refused.
- The binding already names destinations outside the document: `parts.<p>.egress` takes a part or
  a destination name `^[a-z][a-z0-9-]*$`, as `{to, secret, address}`, `address` only for a name
  outside the document (`crates/agenticspec-sim/src/deploy/binding.rs:716-760`;
  `docs/deployment.md:43-69`, the example `chat-relay` at `:62`). The architecture cannot name
  that destination, and nothing ties a sandbox's `egress` to the binding: admission reads only a
  sandbox's `isolation` (`deploy/admit.rs:380-396`, `deploy/bundle.rs:1480-1486`), and
  `egress_undeclared` checks links only (`deploy/grants.rs:388-410`).
- An address in the architecture is refused as `address_in_architecture` (`deploy/bundle.rs:1127-1150`,
  `ADDRESS_KEYS` `address`, `host`, `hostname`, `url`). This stays.
- Secrets are a binding matter only: `parts.<p>.secrets` (`deploy/binding.rs:39-54`, `:244`;
  `deploy/grants.rs:70-80`). The sandbox block already holds them, `Sandbox.secret_grants:
  List<SecretName>` (`blocks/8-place/sandbox.yaml:58-61`, `DefineSandbox` `:129-144`), but the
  sandbox part has no setting for them (`blocks/settings.yaml:109-113`).
- A tool part is packed into a service unit of its own (`deploy/packing.rs:234`), so a call link to
  it leaves the agent's unit and needs a binding egress to the tool (`deploy/grants.rs:388-410`).
  A tool reached through the bridge has no unit and no egress.
- `egress_targets` counts only names that are parts (`crates/agenticspec-sim/src/whole.rs:270-279`).

### Gap 2: an authority over each tool call

- `over` takes a channel part only: `link_rules` refuses any other as `not_a_channel`
  (`check.rs:151-152`, `:1351-1358`; `design/building-blocks.md:312`;
  `kpis/catalogue.yaml:1991-2000`), as the block's `AddLink` does (`not-a-channel`,
  `blocks/9-composition/architecture.yaml:1109-1111`, error `NotAChannel` `:727-728`). The contract
  reads `over` as the channel a value travels in (`crates/agenticspec-sim/src/contract/derive.rs:249-256`),
  and the trace's `over` is that channel (`docs/contract.md:522`).
- Authority is a link `{from: <authority>, to: <part>, carries: grant}`: the authority's
  `authority.decision` port (`derive.rs:128-133`, `:238-248`) and the border rule (`check.rs:1279`).
  One authority part holds one `action_class` (`ToolCategory`) and one `act`
  (`blocks/settings.yaml:163-164`).
- `effect` (`Allow`, `Deny`, `ApprovalRequired`, `agentic.shared.Verdict`,
  `blocks/0-foundation/shared.yaml:141-143`) is an input of `GrantAuthority` and a field of `Grant`
  (`blocks/6-governance/authority.yaml:116-121`, `:659`), not an architecture setting.
- R137 and R139 on main (`CHANGELOG.md:31`, `:33`): a grant may be open-ended (`open_ended`,
  `check.rs:794-822`), names `act` (`authority.yaml:49-56`, `:104-106`), `excludes`
  (`:129-134`), `approver_rule` and `named_approver` (`:76-82`, `:135-142`); `DecideRequest`
  refuses a request no grant covers as `NoGrantCovers` (`:539-548`). That is the default deny.
- The simulator reads only `kind` and `per_run_usd` of an authority (`crates/agenticspec-sim/src/sim.rs:540`)
  and simulates no tool call; a trace records none (`docs/contract.md:533`).
- A call link from an agent to a tool uses `harness.tool-call` with a `to` invariant
  (`derive.rs:230`, `:329-340`). Two call links of one agent to two tools give two `to` clauses
  on one port that contradict on a trace that records the port (`contract/trace.rs:363-386`); no
  trace records it today, so both are `not_checked`.
- A tool part has `kind` and `category` only (`blocks/settings.yaml:70-74`): no argument shapes.

### Part names with a hyphen

Valid today. No rule reads the characters of a part name: `check` takes `parts` as a map and tests
only that a named part exists (`check.rs:1014-1025`, `:1059-1082`); the block's `Part.name` is
`agentic.shared.Name`, a `String` newtype with no pattern (`blocks/0-foundation/shared.yaml:113`,
`architecture.yaml:320`). The contract predicate's part is a letter or `_`, then letters, digits,
`_`, `-` and `.` (`docs/contract.md:208`, `contract/predicate.rs:155-160`); `.` is the nested
address separator (`nest.rs:486`). The patch text form takes a part as a string
(`"draft-commit"`), and a bare name holds no `-` (`crates/agenticspec-patch/src/text.rs:26-28`,
`:221-231`, `lib.rs:409`). A destination or secret name of the binding is `^[a-z][a-z0-9-]*$`
(`deploy/grants.rs:36-46`): an endpoint is named `model-gateway`, never `model_gateway`. This
story adds the test that holds it.

## Outcome

### Gap 1: endpoints, `via`, the sandbox's secrets

- New top-level key `endpoints:`, a map from an endpoint's name to `{summary?: <text>}` (`{}`
  allowed). The address stays the binding's. New gate rule `endpoint_invalid`: `endpoints` not a
  map; a name that is not `^[a-z][a-z0-9-]*$` of at most 63 characters (`grants::is_name`, the
  binding's destination rule); a name that is also a part's; an entry key other than `summary`.
- `sandbox.egress` names parts or endpoints. `egress_without_part` keeps its name and now refuses
  a name that is neither (summary and `how` in `kpis/catalogue.yaml` and `design/building-blocks.md:298`
  say "names no part and no endpoint"). Not breaking: it accepts more.
- New setting `via` on `tool` and `model` parts (`type: string`): the endpoint the part is reached
  through. New gate rule `via_without_endpoint`: `via` names no endpoint.
- New setting `secrets` on `sandbox` (`type: string, list: true, narrows: all`): the secrets what
  runs in the sandbox may read, by name, the block's `secret_grants`. A name that is not
  `^[a-z][a-z0-9-]*$` is `setting_invalid` (in `beside`, `check.rs:794`).
- `egress_targets` counts the distinct parts and endpoints in sandbox egress (`whole.rs:270-279`).
- Nesting: `nest.rs` does not prefix an endpoint name in a nested document's `egress` or `via`
  (`nest.rs:462`, `:524`), and flattening unions the documents' `endpoints`; one name with two
  different entries is `endpoint_invalid`.
- `best.rs` TOP (`crates/agenticspec-sim/src/best.rs:75-89`) gains `endpoints` after `decision_kinds`.

Admission (`deploy bundle`), no new refusal name:

- `egress_undeclared` also when a sandbox's `egress` names an endpoint and the part its `per`
  names (without `per`, no part of its unit) declares no binding egress `to: <endpoint>`; the
  detail names the sandbox and the endpoint.
- A link to a part with `via` is egress to the endpoint: `grants::check` asks for `to: <endpoint>`,
  not `to: <part>`. Packing places a part with `via` `external` unless the binding places it
  (`packing.rs:218-236`), so a tool behind the bridge has no unit and no egress.
- `secret_undeclared` also when a sandbox's `secrets` names a secret no part of the unit of its
  `per` part declares in `parts.<p>.secrets`.

The consumer's shape, with neutral names:

```yaml
endpoints:
  bridge: {summary: "Dialled in by the launcher; tool calls return on its stream."}
  model-gateway: {}
parts:
  worker: {block: agent, harness: coding}
  model:  {block: model, route: frontier, via: model-gateway}
  box:    {block: sandbox, isolation: process, per: worker, egress: [bridge, model-gateway], secrets: [bridge-token]}
  read:   {block: tool, category: read, via: bridge, args: {change_set_id: string, path: string}}
```

Binding: `parts.worker: {secrets: [bridge-token], egress: [{to: bridge, secret: bridge-token,
address: ...}, {to: model-gateway, address: ...}]}`.

No ESS block change for gap 1: an endpoint is a name of the document, as an address is the
binding's; the sandbox block's `secret_grants` already holds the secrets. UNMAPPED: the
architecture block holds no endpoint entity; `AddPart` keeps settings as `Setting` rows.

### Gap 2: a link under an authority

- New link key `under: <authority part>`, and link keys `effect` (`allow`, `deny`,
  `approval_required`, the snake case of `agentic.shared.Verdict`), `action_class`
  (`agentic.shared.ToolCategory`) and `act` (`agentic.authority.Act`, optional). A link under an
  authority is one standing grant (R137): grantee its `from`, scope the `to` tool's part name, its
  effect, class and act, no expiry. A call no such link allows is refused: `NoGrantCovers`.
- `action_class` may be left out when the tool names `category`; it is taken from there. Both
  named and different is `link_grant_invalid`.
- `under` joins the keys `unknown_link_parts` reads (`check.rs:1015`, `design/building-blocks.md:295`,
  `kpis/catalogue.yaml:954`), and an authority named by `under` counts as reached
  (`unreachable_parts`).
- New gate rules, each a `Refusal` variant and a `GATE_KPIS` entry (`check.rs:206-239`):
  - `under_not_authority`: `under` names a part that is not an authority (after `as_not_principal`);
  - `link_grant_invalid`: `effect`, `action_class` or `act` on a link without `under`; `under`
    without `effect`, or without an action class from the link or the tool; `under` on a link that
    does not carry `call` or `tool_call` to a tool part; a value outside its enum;
  - `ungoverned_tool_call`: a part has a call link under an authority and another call link to a
    tool that is under none (default deny would refuse every call on it).
- New tool setting `args`, a new settings type `args`: a map from an argument name
  (`^[a-z][a-z0-9_]*$`) to `string`, `integer`, `number` or `boolean`, a trailing `?` for an
  optional one (`{change_set_id: string, path: string}`). Any other form is `setting_invalid`.
  It narrows no port.

The consumer's tools besides `read`, all under one authority (each of the six has its call link; three shown):

```yaml
  guard:          {block: authority, kind: tool_calls}
  navigate:       {block: tool, category: other,   via: bridge}
  edit:           {block: tool, via: bridge}
  observe:        {block: tool, category: read,    via: bridge}
  run:            {block: tool, category: execute, via: bridge}
  draft-commit:   {block: tool, category: plan,    via: bridge}
links:
  - {from: worker, to: read,         carries: call, under: guard, effect: allow}
  - {from: worker, to: edit,         carries: call, under: guard, effect: allow, action_class: edit}
  - {from: worker, to: draft-commit, carries: call, under: guard, effect: allow}
```

ESS block change, `blocks/9-composition/architecture.yaml`, as R141 added `as` (`:352-376`,
`:1063-1163`): `Link` gains `under_part_id: Optional<PartId>` (relation `under`), `effect:
Optional<agentic.shared.Verdict>`, `action_class: Optional<agentic.shared.ToolCategory>`, `act:
Optional<agentic.authority.Act>`; `AddLink` takes them, with `no-such-under-part` after
`no-such-as-part`, `foreign-under-part` after `foreign-as-part`, `under-not-authority` (predicate
`kind != Authority`, new error `UnderNotAuthority`) after `as-not-principal`, and
`grant-without-authority` (input-only, any of the three without `under_part_id`, new error
`GrantNeedsAuthority`); `added` sets them and `LinkAdded` carries them. New authored scenario
`blocks/scenarios/architecture/link-under-not-authority.yaml`, listed in `blocks/ess-inputs.yaml`
after `link-as-not-principal.yaml`. `scripts/check-layers.sh` passes (layer 9 reads layers 0 and
6). The ESS pin moves to 0.99.27 in `story:ess-pin-and-synthesis-time`; this story's block
change is synthesized under that pin and lands after it.

### What the commands write

- `sim check`: the five new rules above, in `GATE_KPIS` order, one line each naming the part or
  link; every catalog `result.json` gains the five KPIs at 0.
- `sim contract`: a link under an authority uses `harness.tool-call` with `within:
  authority.decision`, so its invariant is `every harness.tool-call@worker inside
  authority.decision@guard` (`derive.rs:218-264`, `:329-340`), not a `to` clause. New contract
  section `grants`, after `invariants`, left out when no link is under an authority (every
  committed contract keeps its bytes):

  ```yaml
  grants:
    - authority: guard
      default: deny
      rules:
        - {from: worker, to: read, effect: allow, action_class: read, args: {change_set_id: string, path: string}}
  ```

  Rules in link order; `act` and `args` only when named. `--check` refuses a contract whose
  `grants` differ from the document's. The `sandbox.sandbox` port's settings carry `egress` with
  endpoint names and `secrets`. `--trace`: one line per authority, `grants <authority>`: `violated`
  when a `harness.tool-call` begin of a governed part has a `to` no rule allows (`allow` or
  `approval_required`), naming the event; `not_checked` when the trace does not record the port.
  The simulator's own traces stay `not_checked`; a runtime's trace is checked.
- `deploy bundle`: the bundle's `contract.document` carries `grants` (`bundle.rs:429`) and its
  architecture document carries `endpoints`, `via` and `secrets` as written. No new bundle key.
  `bundles/sources.sha256` moves (its digest reads the simulator sources).
- Docs: `crates/agenticspec-docs/src/arch.rs` (the key list `:841`, a section on endpoints, `via`
  and sandbox secrets, one on links under an authority and tool `args`, rows of the rule table
  near `:927`); `design/building-blocks.md:293-321`; `docs/deployment.md` (`:43-69`, `:301-302`:
  sandbox endpoints and secrets in `egress_undeclared` and `secret_undeclared`);
  `docs/contract.md` (`:147-163` the link table, `:217-248` the format, `:535-549` the trace
  check); `blocks/settings.yaml` drives the block pages.
- `agenticspec-patch`: `under`, `effect`, `action_class`, `act` join `LINK_FIELDS`
  (`crates/agenticspec-patch/src/lib.rs:51`); a set to null removes each, as for `over`.

## Acceptance

Tests in `crates/agenticspec-sim/tests/cases/` (new modules `sandbox_endpoints.rs` and
`tool_call_authority.rs` with fixtures, listed in `mod.rs`), and in `crates/agenticspec-patch`.

1. `sim check` on the fixture above (endpoints, `via`, `secrets`, six tools under `guard`, a tool
   part named `draft-commit`) prints no refusal and exits 0.
2. `sim check` refuses, one rule each, exit 1: `egress: [nowhere]` (`egress_without_part`);
   `endpoints: {model_gateway: {}}`, an endpoint named as a part, an endpoint key `address`
   (`endpoint_invalid`); `via: nowhere` (`via_without_endpoint`); `secrets: [Bridge_Token]`
   (`setting_invalid`); `under: worker` (`under_not_authority`); `effect: allow` without `under`,
   `under` without `effect`, `under` on a `model_call` link, `action_class: edit` beside tool
   `category: read`, `effect: maybe` (`link_grant_invalid`); a second call link of `worker` to a
   tool with no `under` (`ungoverned_tool_call`); `args: {path: text}` (`setting_invalid`).
3. Hyphen: a document with a tool part `draft-commit` checks clean, its contract's invariant
   `every harness.tool-call@worker inside authority.decision@guard` parses, and the patch
   `set("draft-commit", kind, "commit-draft")` applies.
4. `sim contract` on the fixture writes the `grants` section above and the invariant with `within:
   authority.decision`; `--check` passes on it and exits 1 on a copy with one rule's `effect`
   changed. Every committed contract keeps its bytes.
5. `sim contract --trace` on a hand-written runtime trace fixture: a tool call to `read` only →
   `grants guard: held`, exit 0; a call to a tool no rule allows → `violated` naming the event,
   exit 1; a trace without `harness.tool-call` in `records` → `not_checked`.
6. `deploy bundle` on the fixture with the binding above exits 0; the bundle holds
   `contract.document.grants`, no unit holds a tool part, and the unit of `worker` lists
   `bridge-token`. Without the bridge egress it exits 1 with `egress_undeclared` naming `box` and
   `bridge`; without `parts.worker.secrets` it exits 1 with `secret_undeclared` naming
   `bridge-token`; an `address:` on an endpoint gives `address_in_architecture`.
7. `check_block_parity`: `AddLink` refuses `under-not-authority` and `grant-without-authority` as
   `sim check` does; `ess specify validate --strict-requires` on `blocks/` adds no warning; the
   authored scenario walks the four refusals and a link added under an authority.
8. Generated files written by their tasks and checked: `task ports:generate`, `task ui:panels`,
   `task ui:derive`, `task generate`, `task operator:build`, `task projections:generate`,
   `task catalog:generate` (each `result.json` gains the five KPIs at 0),
   `crates/agenticspec-sim/tests/cases/replay_base.sha256` (`AGENTICSPEC_WRITE_REPLAY_BASE=1`),
   `task bundles:generate`, `task docs:generate`.
9. `task check` passes: no test over 60 s, the test step within 120 s, every build job within the
   pool's 10 minutes. A new test over 5 s is named with its time in the pull request.

## Scope

- `blocks/settings.yaml`: sandbox `secrets`; tool `via`, `args`; model `via`; the egress summary.
- `crates/agenticspec-sim/src/settings.rs`: the settings type `args`.
- `crates/agenticspec-sim/src/check.rs`: `endpoints`, the five rules, `under` in the link keys,
  `beside` for `secrets`. `nest.rs` (endpoints unprefixed, unioned), `whole.rs` (`egress_targets`),
  `best.rs` (`TOP`).
- `crates/agenticspec-sim/src/contract/derive.rs`, `contract/mod.rs`, `contract/trace.rs`: `within`
  for governed calls, the `grants` section, its check and its trace check.
- `crates/agenticspec-sim/src/deploy/grants.rs`, `deploy/packing.rs`: sandbox endpoints and
  secrets, `via`.
- `crates/agenticspec-patch/src/lib.rs`: `LINK_FIELDS`.
- `blocks/9-composition/architecture.yaml`, `blocks/scenarios/architecture/`,
  `blocks/ess-inputs.yaml`.
- `kpis/catalogue.yaml`: five entries (block `architecture`, kind `correctness`, unit `count`,
  `gate: true`, `reads` `PartAdded` or `LinkAdded`, status `simulated`, source `design`), the
  summaries of `egress_without_part`, `unknown_link_parts` and `egress_targets`.
- `crates/agenticspec-docs/src/arch.rs`, `design/building-blocks.md`, `docs/contract.md`,
  `docs/deployment.md`, `CHANGELOG.md` (`## [Unreleased]`, Added: two lines).
- Tests: `crates/agenticspec-sim/tests/cases/` (two modules, fixtures, `check_block_parity.rs`,
  `replay_base.sha256`), `crates/agenticspec-patch/tests`.
- Generated, by the tasks of acceptance 8: `blocks/ports.json`, `ui/views/`, `ui/operator/built/`,
  `crates/agenticstudio/src/generated/architecture/`, `architectures/projections/`,
  `website/static/catalog/`, `bundles/`, `docs/blocks/`, `docs/architectures/`, `docs/catalog/`,
  `docs/kpis-catalogue.md`, `docs/fields/`, `website/static/`, `website/src/generated/`.

## Shared surfaces

- `story:ess-pin-and-synthesis-time` (active) moves the pin to 0.99.27 and regenerates from
  `blocks/`; this story lands after it (`depends_on`).
- `story:governance-types` and `story:caller-checks-for-session-control-and-grants` edit
  `blocks/6-governance/authority.yaml`; this story reads its types and does not edit it.
- `story:guards-and-limits` (draft) proposes an approval gate on a link; `effect:
  approval_required` under an authority is the grant's verdict, not that guard kind.

## Breaking

None. Every new key, setting, block input and contract section is optional;
`egress_without_part` accepts more; no committed architecture, contract or bundle changes apart
from the KPIs at 0 and the source digests.

## Not in this story

- Simulating tool calls and their decisions: the simulator models none today (`sim.rs:540`).
- `excludes`, `condition` and `approver_rule` per link: a governed link is the grant's class,
  act and effect only; the authority part's own settings are unchanged.
- The two `to` invariants of one agent's call links to two tools that are under no authority
  (`trace.rs:363-386`): a finding for its own story.
- Argument values: `args` types the shape; matching paths or ids is the runtime guard's.

## Open choices

- D1, the key that names the authority on a link. A: new key `under` (default). B: `over` takes an
  authority part too; it would change what `over` means in the contract and the trace.
- D2, the form of `args`. A: a flat map from name to `string`, `integer`, `number`, `boolean`,
  `?` for optional (default). B: a JSON Schema per tool.
- D3, `via` on model parts as well as tools. A: both (default), so a model reached through the
  gateway endpoint has no unit. B: tools only; the binding declares egress to the model part.
