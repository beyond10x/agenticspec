---
format: aep.planning-md/3
id: story:sandbox-endpoints-and-tool-call-authority
kind: story
status: implemented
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
  path: crates/agenticspec-sim/src/contract/trace.rs
- confidence: inferred
  path: crates/agenticspec-sim/src/deploy/binding.rs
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
  path: docs/studio.md
- confidence: inferred
  path: kpis/catalogue.yaml
- confidence: inferred
  path: ui/operator/built
- confidence: inferred
  path: ui/operator/built.sources.sha256
- confidence: inferred
  path: ui/views
- confidence: inferred
  path: website/src/generated
- confidence: inferred
  path: website/static
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-12-01T14:18:34Z", actor: "human:operator", revision: 6}
- {from: "proposed", to: "active", at: "2026-12-01T14:18:35Z", actor: "human:operator", revision: 7}
- {from: "active", to: "implemented", at: "2026-12-01T16:13:26Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1}}}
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

- New top-level key `endpoints:`, a map from an endpoint's name to `{summary?: <text>, ingress?:
  <ingress name>}` (`{}` allowed). Two kinds (D-sb1):
  - without `ingress`: an outbound destination of the binding; its address is the binding's
    (`parts.<p>.egress` as `{to, secret, address}`);
  - with `ingress`: reached over that ingress of the architecture, dialled in from outside. It has
    no address: admission asks no binding egress to it and the bundle writes no egress rule for
    it. A binding egress `to:` it is `binding_invalid` (`egress_problems`,
    `crates/agenticspec-sim/src/deploy/binding.rs:721-760`, which reads the document's parts
    already). It may be listed in a sandbox's `egress`.
- New gate rule `endpoint_invalid`: `endpoints` not a map; a name that is not `^[a-z][a-z0-9-]*$`
  of at most 63 characters (`grants::is_name`, the binding's destination rule); a name that is also
  a part's; an entry key other than `summary` and `ingress`, `address` included (D-sb7); an
  `ingress` that names no ingress in effect (`contract::ingress::effective`,
  `contract/ingress.rs:290-335`: a declared one or a default in effect). The line names the
  endpoint and the key.
- `sandbox.egress` names parts or endpoints of either kind. `egress_without_part` keeps its name and
  now refuses a name that is neither (summary and `how` in `kpis/catalogue.yaml` and
  `design/building-blocks.md:298` say "names no part and no endpoint"). Not breaking: it accepts
  more.
- New setting `via` on `tool` and `model` parts (`type: string`): the endpoint the part is reached
  through. New gate rule `via_without_endpoint`: `via` names no endpoint.
- New gate rule `via_not_in_egress` (D-sb6), the counterpart of `external_store_not_in_egress`
  (`check.rs:966-997`): a link from a part to a tool or model part whose `via` names an endpoint
  without `ingress`, where the calling part is named by the `per` of a sandbox part whose `egress`
  does not name that endpoint. The sandbox part holds the relation: its `per` names the parts it
  holds (`names(&p["per"])`, `check.rs:984`), as for external stores; the tool or model part is in
  no sandbox (packed `external`, below), so the caller's sandbox is the one read. The refusal's
  part is the sandbox; the line names the endpoint, the caller and the part reached. A caller in no
  sandbox is not refused, as for external stores. An endpoint with `ingress` is not asked for: it
  may be listed, it need not be (D-sb1).
- New setting `secrets` on `sandbox` (`type: string, list: true, narrows: all`): the secrets what
  runs in the sandbox may read, by name, the block's `secret_grants`. A name that is not
  `^[a-z][a-z0-9-]*$` is `setting_invalid` (in `beside`, `check.rs:794`).
- `egress_targets` counts the distinct parts and endpoints in sandbox egress (`whole.rs:270-279`).
- Nesting: `nest.rs` prefixes no endpoint name. `prefix_part` (`nest.rs:520-547`) and
  `names_written` (`:454-479`) leave a name in `egress` that is an endpoint of the nested document
  as written, and `via` is in neither key list. Flattening unions the documents' `endpoints`
  (`merge`, `nest.rs:573-624`); one name with two different entries is `endpoint_invalid`, the
  same entry twice is one. Nested ingresses do not survive flattening (`merge` keeps the outer
  document's keys), so an endpoint's `ingress` is checked against the flattened document's
  ingresses.
- `best.rs` TOP (`crates/agenticspec-sim/src/best.rs:77-89`) gains `endpoints` after
  `decision_kinds`, before `view`.

Admission (`deploy bundle`), no new refusal name:

- `egress_undeclared` also when a sandbox's `egress` names an endpoint without `ingress` and the
  part its `per` names (without `per`, no part of its unit) declares no binding egress `to:
  <endpoint>`; the detail names the sandbox and the endpoint.
- A link to a part with `via` is egress to the endpoint: `grants::check` (`deploy/grants.rs:387-410`)
  asks for `to: <endpoint>`, not `to: <part>`, and for an endpoint with `ingress` asks for none.
  Packing places a tool part with `via` `external` unless the binding places it
  (`packing.rs:218-236`), so a tool behind the bridge has no unit. A model part is `external`
  already unless the binding places it (`packing.rs:224-225`); for a model `via` changes the
  destination admission asks for, `model-gateway` instead of `model`.
- `secret_undeclared` also when a sandbox's `secrets` names a secret no part of the unit of its
  `per` part declares in `parts.<p>.secrets`.
- `binding_invalid` when a binding egress names an endpoint with `ingress`.

The consumer's shape, with neutral names:

```yaml
endpoints:
  bridge: {ingress: launch, summary: "Dialled in by the launcher; tool calls return on its stream."}
  model-gateway: {}
parts:
  launcher: {block: principal, kind: service}
  worker: {block: agent, harness: coding}
  model:  {block: model, route: frontier, via: model-gateway}
  box:    {block: sandbox, isolation: process, per: worker, egress: [bridge, model-gateway], secrets: [bridge-token]}
  read:   {block: tool, category: read, via: bridge, inputs: {change_set_id: string, path: string}}
ingress:
  launch: {audience: launcher, ...}
```

`launch` is an ingress whose audience is the launcher, written as
`architectures/workstation-ingress.yaml:31-41` writes `user`; the fixture's ingress passes `sim
contract`. Binding: `parts.worker: {secrets: [bridge-token], egress: [{to: model-gateway, address:
...}]}`; the bridge, reached over `launch`, takes no egress entry.

No ESS block change for gap 1: an endpoint is a name of the document, as an address is the
binding's; the sandbox block's `secret_grants` already holds the secrets. UNMAPPED: the
architecture block holds no endpoint entity; `AddPart` keeps settings as `Setting` rows.

### Gap 2: a link under an authority

- New link key `under: <authority part>`, on a `call` link from an agent part to a tool part only
  (D-sb4), and link key `action_class` (`agentic.shared.ToolCategory`, snake case). No per-link
  `effect` and no `act` (D-sb2). A link under an authority is one standing grant (R137) whose
  effect is `Allow`: grantee its `from`, scope the `to` tool's part name, its action class, every
  act of the class, no expiry. A call no such link allows is refused: `NoGrantCovers`, the default
  deny.
- `action_class` may be left out when the tool names `category`; it is taken from there. Both
  named and different is `link_grant_invalid`.
- `under` joins the keys `unknown_link_parts` reads (`check.rs:1015`, `design/building-blocks.md:295`,
  `kpis/catalogue.yaml:954`), and an authority named by `under` counts as reached
  (`unreachable_parts`).
- `under` joins the link keys nesting renames: `names_written` (`nest.rs:457`) and `prefix_link`
  (`nest.rs:552`), as R141 added `as` (43f15b8a).
- Unchanged, as for `as`: the query relation `link`
  (`crates/agenticspec-records/src/sq/architecture.rs:15`, fields `index, from, to, carries,
  over`) and the rendered links (`crates/agenticspec-render/src/architecture/mod.rs:68`, `from, to,
  carries, over`).
- New gate rules, each a `Refusal` variant and a `GATE_KPIS` entry (`check.rs:208-242`; positions
  under "What the commands write"):
  - `under_not_authority`: `under` names a part that is not an authority, or an authority whose
    `kind` is `budget` (D-sb5);
  - `link_grant_invalid`: `action_class` on a link without `under`; `under` on a link that is not a
    `call` from an agent part to a tool part (D-sb4); `under` without an action class from the
    link or the tool; an `action_class` that is no `ToolCategory` value; an `action_class` beside a
    tool `category` that differs;
  - `ungoverned_tool_call`: a part has a call link under an authority and another call link to a
    tool that is under none (default deny would refuse every call on it).
- New tool setting `inputs` (D-sb3), a new settings type `inputs`: a map from an input name
  (`^[a-z][a-z0-9_]*$`) to `string`, `integer`, `number` or `boolean`, a trailing `?` for an
  optional one (`{change_set_id: string, path: string}`). Any other form is `setting_invalid`.
  It narrows no port.

The consumer's tools besides `read`, all under one authority (each of the six has its call link;
three shown):

```yaml
  guard:          {block: authority, kind: tool_calls}
  navigate:       {block: tool, category: other,   via: bridge}
  edit:           {block: tool, via: bridge}
  observe:        {block: tool, category: read,    via: bridge}
  run:            {block: tool, category: execute, via: bridge}
  draft-commit:   {block: tool, category: plan,    via: bridge}
links:
  - {from: worker, to: model,        carries: model_call}
  - {from: worker, to: read,         carries: call, under: guard}
  - {from: worker, to: edit,         carries: call, under: guard, action_class: edit}
  - {from: worker, to: draft-commit, carries: call, under: guard}
```

ESS block change, `blocks/9-composition/architecture.yaml`, as R141 added `as` (`:352-376`,
`:1063-1163`): `Link` gains `under_part_id: Optional<PartId>` (relation `under`) and
`action_class: Optional<agentic.shared.ToolCategory>`; `AddLink` takes them, with
`no-such-under-part` after `no-such-as-part`, `foreign-under-part` after `foreign-as-part`,
`under-not-authority` (predicate `kind != Authority`, new error `UnderNotAuthority`) after
`as-not-principal`, and `grant-without-authority` (input-only, `action_class` without
`under_part_id`, new error `GrantNeedsAuthority`); `added` sets them and `LinkAdded` carries them.
A budget authority and the other cases of `link_grant_invalid` are `sim check`'s alone: an
authority's `kind` is a `Setting` row the predicate does not read. New authored scenario
`blocks/scenarios/architecture/link-under-not-authority.yaml`, listed in `blocks/ess-inputs.yaml`
after `link-as-not-principal.yaml`. `scripts/check-layers.sh` passes (layer 9 reads layers 0 and
6). The block change adds no command, event or view name, so `blocks/ports.json` changes only in
its `sources_sha256`, which hashes `ess-inputs.yaml` and every file it lists
(`crates/agenticspec-sim/src/contract/ports.rs:1026-1061`). The ESS pin moves to 0.99.27 in
`story:ess-pin-and-synthesis-time`; this story's block change is synthesized under that pin and
lands after it.

### What the commands write

- `sim check`: the six new rules, one line each naming the part or link, at these positions of
  `GATE_KPIS` (`check.rs:208-242`):
  - `endpoint_invalid` after `decision_kind_unknown`;
  - `via_without_endpoint` after `egress_without_part`;
  - `under_not_authority`, `link_grant_invalid`, `ungoverned_tool_call`, in this order, after
    `as_not_principal`;
  - `via_not_in_egress` after `external_store_not_in_egress`.

  Every catalog `result.json` gains the six KPIs at 0.
- `sim contract`: a link under an authority uses `harness.tool-call` with `within:
  authority.decision`. The `Inside` clause's `within` part is the link's `to` today
  (`contract/derive.rs:328-336`); for a governed link it is the link's `under`, so the invariant is
  `every harness.tool-call@worker inside authority.decision@guard`, and the `under` part uses
  `authority.decision` (added to the link's uses, `derive.rs:218-264`). New contract section
  `grants`, after `invariants` and before `border` (in `derive.rs`: the `Contract` struct `:49`,
  `text` `:562`, `parse` `:624`, `check` `:398`, its invariant loop `:435`, `to_value` and
  `digest` `:552-560`), left out when no link is under an authority:

  ```yaml
  grants:
    - authority: guard
      default: deny
      rules:
        - {from: worker, to: read, action_class: read, inputs: {change_set_id: string, path: string}}
  ```

  Rules in link order; `inputs` only when named. `--check` refuses a contract whose `grants` differ
  from the document's. The `sandbox.sandbox` port's settings carry `egress` with endpoint names and
  `secrets`. `--trace`: one line per authority, in the format of the invariant lines
  (`cli.rs:941-947`, `"{status:<11} {link} ({uses} uses)"` and `: <detail>` when there is one),
  the link written `grants <authority>`, the uses the `harness.tool-call` begins of governed parts
  read: `violated` when such a begin has a `to` no rule names, detail `harness.tool-call@<part>:
  event <i> to <tool>, which no rule of <authority> allows`, refused as `invariant_violated` with
  `` link `grants <authority>`: <detail> ``, exit 1; `not_checked` when the trace does not record
  `harness.tool-call`. The simulator's own traces stay `not_checked`; a runtime's trace is checked.
- Committed contracts: the derivation of a document with no `under` is unchanged, but every
  contract carries `ports_digest`, the `sources_sha256` of `blocks/ports.json` (`derive.rs:51`,
  `:383`), and the block change moves it. Each committed contract changes in its `ports_digest`
  line only: `ui/views/examples/*.contract.yaml` (`task ui:derive`) and
  `website/static/**/*.contract.yaml` (`task docs:generate`, `task catalog:generate`), with what
  holds their digest: `ui/views/examples/ports.json`, `ui/views/examples/*.sources.sha256`,
  `ui/views/blocks.sources.sha256`, `ui/operator/built.sources.sha256`,
  `website/static/architectures/*.html`, `website/static/catalog/*/sources.sha256` and the
  bundles, as at R141 (43f15b8a).
- `deploy bundle`: the bundle's `contract.document` carries `grants` (`bundle.rs:429`) and its
  architecture document carries `endpoints`, `via` and `secrets` as written. No new bundle key.
  `bundles/sources.sha256` moves (its digest reads the simulator sources).
- Docs: `crates/agenticspec-docs/src/arch.rs` (the key list `:841`, a section on endpoints of both
  kinds, `via` and sandbox secrets, one on links under an authority and tool `inputs`, rows of the
  rule table near `:927`); `design/building-blocks.md:293-321`; `docs/deployment.md` (`:43-69`,
  `:301-302`: sandbox endpoints and secrets in `egress_undeclared` and `secret_undeclared`, and
  `binding_invalid` for an egress to an endpoint with `ingress`); `docs/contract.md` (`:147-163`
  the link table, `:184-198` the routing invariants: a governed call's line `every
  harness.tool-call@worker inside authority.decision@guard`, the part being the link's `under`,
  `:217-248` the format, `:535-549` the trace check); `docs/studio.md:86` (the `add(link{...})`
  row gains `under: U` and `action_class: "c"`, both optional); `blocks/settings.yaml` drives the
  block pages.
- `agenticspec-patch`: `under` and `action_class` join `LINK_FIELDS`
  (`crates/agenticspec-patch/src/lib.rs:51`); a set to null removes each, as for `over` and `as`.

## Acceptance

Tests in `crates/agenticspec-sim/tests/cases/` (new modules `sandbox_endpoints.rs` and
`tool_call_authority.rs` with fixtures, listed in `mod.rs`; cases in `nest.rs`), and in
`crates/agenticspec-patch/tests/main.rs`.

1. `sim check` on the fixture above (endpoints `bridge` over ingress `launch` and `model-gateway`
   without one, `via`, `secrets`, six tools under `guard`, a tool part named `draft-commit`) prints
   no refusal and exits 0; its `egress_targets` is 2.
2. `sim check` refuses, one rule each, exit 1:
   - `egress: [nowhere]` (`egress_without_part`);
   - `endpoints: {model_gateway: {}}`, an endpoint named as a part, an endpoint key `address`, an
     endpoint `ingress: nowhere` (`endpoint_invalid`);
   - `via: nowhere` (`via_without_endpoint`);
   - `box` with `egress: [bridge]` (`via_not_in_egress` naming `box`, `model-gateway`, `worker`
     and `model`); `box` with `egress: [model-gateway]` passes, `bridge` being reached over an
     ingress;
   - `secrets: [Bridge_Token]` (`setting_invalid`);
   - `under: worker`, and `under: spend` with `spend: {block: authority, kind: budget}`
     (`under_not_authority`);
   - `action_class: edit` without `under`, `under` on the `model_call` link, `under` on a `call`
     link from `worker` to a part that is no tool, `under` on the link to `edit` without its
     `action_class`, `action_class: edit` beside tool `category: read`, `action_class: launch`
     (`link_grant_invalid`);
   - a second call link of `worker` to a tool with no `under` (`ungoverned_tool_call`);
   - `inputs: {path: text}` (`setting_invalid`).
3. Hyphen: a document with a tool part `draft-commit` checks clean, its contract's invariant
   `every harness.tool-call@worker inside authority.decision@guard` parses, and the patch
   `set("draft-commit", kind, "commit-draft")` applies.
4. `sim contract` on the fixture writes the `grants` section above, and for each governed link the
   invariant with `within: authority.decision` and the predicate `every harness.tool-call@worker
   inside authority.decision@guard`, `guard` using `authority.decision`; `--check` passes on it and
   exits 1 on a copy with one rule's `action_class` changed. `blocks/ports.json` differs from main
   only in `sources_sha256`, and every committed `*.contract.yaml` only in its `ports_digest` line.
5. `sim contract --trace` on hand-written runtime trace fixtures that record `harness.tool-call`
   and `authority.decision`:
   - one call of `worker` to `read`, inside a decision of `guard`: prints the line
     `held        grants guard (1 uses)`, exit 0;
   - that call and one to `shell`, which no rule names, at event `<i>`: prints
     `violated    grants guard (2 uses): harness.tool-call@worker: event <i> to shell, which no rule of guard allows`
     and exits 1 with `invariant_violated` and `` link `grants guard` ``;
   - a trace without `harness.tool-call` in `records`: prints
     `not_checked grants guard (0 uses): the trace does not record harness.tool-call`.
6. `deploy bundle` on the fixture with the binding above exits 0; the bundle holds
   `contract.document.grants`, no unit holds a tool part, the unit of `worker` lists
   `bridge-token`, and its egress has `model-gateway` and no entry for `bridge`. It exits 1:
   - without the `model-gateway` egress, with `egress_undeclared` naming `box` and
     `model-gateway`, and with `egress_undeclared` naming the link `worker -> model` and
     `model-gateway`;
   - with an egress `{to: bridge, address: ...}`, with `binding_invalid` naming `bridge` and the
     ingress `launch`;
   - without `parts.worker.secrets`, with `secret_undeclared` naming `bridge-token`;
   - with an `address:` on an endpoint, with `architecture_refused` whose line is
     `endpoint_invalid` naming the endpoint and the key `address`, as `sim check` prints it
     (D-sb7).
7. `check_block_parity`: `AddLink` refuses `under-not-authority` and `grant-without-authority` as
   `sim check` does; `ess specify validate --strict-requires` on `blocks/` adds no warning; the
   authored scenario walks the four refusals and a link added under an authority.
8. Nesting, in `tests/cases/nest.rs`: a nested document with `endpoints: {bridge: {}}`, a sandbox
   `egress: [bridge]`, a tool `via: bridge` and a link `under: guard` flattens to `egress:
   [bridge]` and `via: bridge` unprefixed and `under: <module>.guard`; the flattened `endpoints`
   are the union of the outer and nested ones; the same entry in both is one entry and checks
   clean; `bridge: {}` outside and `bridge: {summary: x}` inside is `endpoint_invalid` naming
   `bridge`.
9. `best::yaml` of a document with `decision_kinds`, `endpoints` and `view` writes them in that
   order.
10. `agenticspec-patch`: `add(link{from: worker, to: edit, carries: "call", under: guard,
    action_class: "edit"})` applies, and setting `under` to null removes it.
11. Generated files written by their tasks and checked: `task ports:generate`, `task ui:panels`,
    `task ui:derive`, `task generate`, `task operator:build`, `task projections:generate`,
    `task catalog:generate` (each `result.json` gains the six KPIs at 0),
    `crates/agenticspec-sim/tests/cases/replay_base.sha256` (`AGENTICSPEC_WRITE_REPLAY_BASE=1`),
    `task bundles:generate`, `task docs:generate`.
12. `task check` passes: no test over 60 s, the test step within 120 s, every build job within the
    pool's 10 minutes. A new test over 5 s is named with its time in the pull request.

## Scope

- `blocks/settings.yaml`: sandbox `secrets`; tool `via`, `inputs`; model `via`; the egress summary.
- `crates/agenticspec-sim/src/settings.rs`: the settings type `inputs`.
- `crates/agenticspec-sim/src/check.rs`: `endpoints`, the six rules, `under` in the link keys,
  `beside` for `secrets`. `nest.rs` (endpoints unprefixed and unioned, `under` at `:457` and
  `:552`), `whole.rs` (`egress_targets`), `best.rs` (`TOP`).
- `crates/agenticspec-sim/src/contract/derive.rs` (`:49`, `:218-264`, `:328-336`, `:398-460`,
  `:552-622`, `:624`), `contract/trace.rs`: `within` for governed calls, the `grants` section,
  its check and its trace check.
- `crates/agenticspec-sim/src/deploy/grants.rs`, `deploy/packing.rs`, `deploy/binding.rs`:
  sandbox endpoints and secrets, `via`, egress to an endpoint with `ingress`.
- `crates/agenticspec-patch/src/lib.rs`: `LINK_FIELDS`.
- `blocks/9-composition/architecture.yaml`, `blocks/scenarios/architecture/`,
  `blocks/ess-inputs.yaml`.
- `kpis/catalogue.yaml`: six entries (block `architecture`, kind `correctness`, unit `count`,
  `gate: true`, `reads` `PartAdded` or `LinkAdded`, status `simulated`, source `design`), the
  summaries of `egress_without_part`, `unknown_link_parts` and `egress_targets`.
- `crates/agenticspec-docs/src/arch.rs`, `design/building-blocks.md`, `docs/contract.md`,
  `docs/deployment.md`, `docs/studio.md`, `CHANGELOG.md` (`## [Unreleased]`, Added: two lines).
- Tests: `crates/agenticspec-sim/tests/cases/` (two modules, fixtures, `nest.rs`,
  `check_block_parity.rs`, `replay_base.sha256`), `crates/agenticspec-patch/tests`.
- Generated, by the tasks of acceptance 11: `blocks/ports.json`, `ui/views/` (with
  `ui/views/examples/*.contract.yaml`, `ui/views/examples/ports.json` and the `*.sources.sha256`
  beside them), `ui/operator/built/`, `ui/operator/built.sources.sha256`,
  `crates/agenticstudio/src/generated/architecture/`, `architectures/projections/`,
  `website/static/` (with `website/static/**/*.contract.yaml`, the architecture pages and
  `website/static/catalog/*/sources.sha256` and `result.json`), `bundles/`, `docs/blocks/`,
  `docs/architectures/`, `docs/catalog/`, `docs/kpis-catalogue.md`, `docs/fields/`,
  `website/src/generated/`.
- Unchanged: `crates/agenticspec-records/src/sq/architecture.rs`,
  `crates/agenticspec-render/src/architecture/mod.rs`, `blocks/6-governance/authority.yaml`.

## Shared surfaces

- `story:ess-pin-and-synthesis-time` (active) moves the pin to 0.99.27 and regenerates from
  `blocks/`; this story lands after it (`depends_on`).
- `story:governance-types` and `story:caller-checks-for-session-control-and-grants` edit
  `blocks/6-governance/authority.yaml`; this story reads its types and does not edit it.
- `story:guards-and-limits` (draft) proposes an approval gate on a link; this story has no verdict
  on a link (D-sb2), so an approval stays that story's.

## Breaking

None for a document: every new key, setting, block input and contract section is optional;
`egress_without_part` accepts more; no committed architecture changes. Derived files move as at
R141 (43f15b8a): `blocks/ports.json` in its `sources_sha256` only, so every committed contract in
its `ports_digest` line, with the bundles, pages and source digests that hold it; each catalog
`result.json` gains the six KPIs at 0. A contract committed outside this repository against the
old ports file fails `sim contract --check` on `ports_digest` until it is written again, as after
every block change.

## Not in this story

- Simulating tool calls and their decisions: the simulator models none today (`sim.rs:540`).
- A verdict other than allow on a link (`deny`, `approval_required`), a per-link `act`, and
  `excludes`, `condition` and `approver_rule` per link: a governed link is an allow grant of one
  action class (D-sb2); the authority part's own settings are unchanged.
- The two `to` invariants of one agent's call links to two tools that are under no authority
  (`trace.rs:363-386`): a finding for its own story.
- Input values: `inputs` types the shape; matching paths or ids is the runtime guard's.

## Decisions taken on default

- D-sb1, an endpoint reached over an ingress, agreed with the consumer: `endpoints.<name>:
  {summary?, ingress?}`. `ingress` names an ingress in effect, else `endpoint_invalid`. Such an
  endpoint has no address; admission asks no binding egress to it, the bundle writes no egress rule
  for it, a binding egress to it is `binding_invalid`; it may be listed in `sandbox.egress`. An
  endpoint without `ingress` is an outbound address of the binding. Acceptance 1, 2 and 6 hold both.
- D-sb2, no per-link `act`, no `effect`. With `effect` kept at the one value `allow`, every
  governed link repeats a key that says nothing, and `link_grant_invalid` grows three cases
  (`effect` without `under`, `under` without `effect`, a value other than `allow`). `under` alone
  suffices, and an `effect` added later as an optional key that defaults to `allow` accepts every
  document this story accepts, so the room is kept without the key. The block's `Link` gains no
  `effect` and the contract's rules carry none.
- D-sb3, the tool setting is `inputs`, not `args`: the binding's `parts.<p>.args` are a process's
  arguments (`deploy/binding.rs:35-51`). Same flat map.
- D-sb4, `under` only on a `call` link from an agent part to a tool part, the link that uses
  `harness.tool-call` (`derive.rs:230`); on any other link it is `link_grant_invalid`.
- D-sb5, `under` naming an authority whose `kind` is `budget` is `under_not_authority`: a budget's
  link uses `authority.budget` (`derive.rs:238-248`) and decides spend, not a call.
- D-sb6, new gate rule `via_not_in_egress`: the sandbox read is the caller's, the one whose `per`
  names the link's `from`, as `external_store_not_in_egress` reads it (`check.rs:984`); the tool
  or model part is packed `external` and is in no sandbox. Position after
  `external_store_not_in_egress`; a catalogue entry like the other five.
- D-sb7, critic finding 1: `endpoint_invalid` refuses an `address` key on an endpoint, and
  acceptance 6 expects that refusal. `deploy bundle` runs `sim check`'s rules before admission
  (`cli.rs:1357-1361`), so `address_in_architecture` (`deploy/bundle.rs:315`) is never reached for
  it; one rule refuses it in both commands. `address_in_architecture` stays for every other place.

## Open choices

- D1, the key that names the authority on a link. A: new key `under` (default). B: `over` takes an
  authority part too; it would change what `over` means in the contract and the trace.
- D2, the form of `inputs`. A: a flat map from name to `string`, `integer`, `number`, `boolean`,
  `?` for optional (default). B: a JSON Schema per tool.
- D3, `via` on model parts as well as tools. A: both (default): a model part is `external` already
  (`packing.rs:224-225`), and `via` makes admission ask for egress to the gateway endpoint instead
  of to the model part. B: tools only; the binding declares egress `to: model` with its address.
