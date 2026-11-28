# agenticspec UI

`agenticspec.ui.yaml` is the UI as an `ess-ui/1` document. It reads the views of
`agenticspec.view` (`spec/domains/view.yaml`), which the `session-view` component serves, and takes
live events on two channels. It is checked against the specification and tested headless; the live
UI is not generated from it but written by hand in `app/` (see below):

```console
ess ui check --path ui/agenticspec.ui.yaml --model spec
ess ui test --path ui/agenticspec.ui.yaml ui/tests/session.yaml
ess ui run --tui --path ui/agenticspec.ui.yaml
```

## Pages

| page | shell | what |
|---|---|---|
| `overview` | `app` | KPI metrics over all sessions, and the sessions table |
| `session` | `app` | one session: page kind `session_view` |
| `embed.session` | `embed` | the same view in a frame with nothing but the page, plus the host slot `SessionLanes` |
| `embed.timeline` | `embed` | metrics, the session's cost over time, agents with a context and a cost chart each |
| `embed.events` | `embed` | metrics, lanes by event kind, event log |

Every session page takes the path parameter `session_id`; each of its reads and its channel are
narrowed by it. A host that shows one session (the LLM gateway UI) opens an `embed.*` page.

## The app

`app/` is the live UI: Vue 3, Vite and TypeScript, written by hand over the types of
`app/src/generated/` (`ess generate types`). `app/src/testing/fixtures.ts` answers its views from
`fixtures/` for the unit tests and the browser tests of `app/e2e/` (`task check:app`).

## The design system and the studio app

`kit/` is the design system every generated page draws with: tokens taken from the docs site, a
light and a dark theme, and the `Kit*` components; its gallery shows them all (`task check:ui-kit`).
`studio/` is the agenticstudio app, generated from `../studio/studio.ui.yaml` by `agenticspec ui
generate` into `studio/src/generated/` (`task ui:generate`), with its host slots in
`studio/src/slots/`. Both share `package.json` here; `docs/studio.md` describes the app.

## Served from the local store

```console
task ui:build          # build the app of ui/app into target/ui/www
agenticspec serve      # http://127.0.0.1:7420/, the store synced every 5 seconds
```

`agenticspec serve` answers the views of `session-view` (`GET /view/views/<view>`) from
`<state-dir>/sessions.db`, serves `target/ui/www` (or `$AGENTICSPEC_UI_DIR`) for every other path, and streams the two channels as server-sent events:
`GET /view/channels/sessions` and `GET /view/channels/session_events?session_id=<id>`, one message
per event (`event:` its qualified name, `data:` its wire JSON, `id:` the `seq` of an
`EventAppended`; a reconnect with `Last-Event-ID` gets what followed).

Sign-in: the pages say `actor: from_session`, and the views grant `agenticspec.view.Viewer`. The
local server listens on 127.0.0.1 only and answers every request as that one `Viewer`; it reads no
`Authorization` header. A host that serves the views to more than its own user authenticates the
caller before `dispatch` instead.

## Fixtures

`fixtures/index.yaml` names one file per view and one script per channel. The files are JSON (YAML
reads them). Synthetic data only: no session of `~/.claude`, no content.

| file | view | rows |
|---|---|---|
| `sessions.json` | `agenticspec.view.SessionList` | one per session; `SessionById` is answered from it |
| `agents.json` | `agenticspec.view.SessionAgents` | one per agent of every session |
| `events.json` | `agenticspec.view.SessionEvents` | one per view event of every session |
| `turns.json` | `agenticspec.view.SessionTurns` | the rows of `events.json` with `kind` `model_turn`; `AgentTurns` is answered from it |
| `checks.json` | `agenticspec.view.SessionChecks` | one per check of every session |

A view file is

```json
{"view": "agenticspec.view.SessionList", "rows": [{"session_id": "...", "project": "...", "...": 0}]}
```

and a row holds the fields of the view as `spec/domains/view.yaml` declares them, by their names:
a `Timestamp` is RFC 3339 text in UTC, a `Binary64` a JSON number, an enum its variant
(`ClaudeCode`, `Main`, `model_turn`), an absent `Optional` field is left out. `event_id` is
`<session_id>.<seq>`, with a dot: a row key is one segment of a node path, which `/` separates.
A renderer narrows rows to a read's parameters by the field of the same name (`session_id`,
`agent`), so a file holds the rows of every session.

| script | channel | entries |
|---|---|---|
| `scripts/sessions.json` | `sessions` | `SessionUpdated` |
| `scripts/session_events.json` | `session_events` | `EventAppended`, `AgentUpdated`, `SessionUpdated` of one session |

A script is

```json
{"channel": "session_events", "session": {"session_id": "..."}, "loop": true,
 "events": [{"at": "2s", "event": "agenticspec.view.EventAppended", "payload": {"event_id": "...", "...": 0}},
            {"at": "10s", "lifecycle": "reconnecting"}]}
```

`session` is required on `session_events` (the channel has one instance per `session_id`); `at`
is the offset from the start of the script; a payload is the event's fields, which are the fields
of the row it adds or replaces. A live source (the gateway) sends the same payloads on the
channel.

## Block panels

`views/` holds the panels of the building blocks, generated from `blocks/` and never edited by
hand:

```console
agenticspec ui panels           # task ui:panels: write views/
agenticspec ui panels --check   # held by task check:ui
ess ui check --path ui/views/blocks.ui.yaml --model blocks
ess ui run --tui --path ui/views/blocks.ui.yaml
```

| file | what |
|---|---|
| `views/blocks.ui.yaml` | an `ess-ui/1` document over the system `agentic`: one widget per view, named as the view (`agentic.agent.Agents`), and a gallery page per block that places each of its widgets |
| `views/fixtures/` | three synthetic rows per view, in the format above, and one script per block channel that plays each event once |
| `views/blocks.sources.sha256` | the SHA-256 of every input: `ess --version`, `blocks/ess-inputs.yaml` and each file it lists, and the generator's sources |
| `views/serve.fixtures.json` | what `agenticspec ui serve` answers from, built into the binary: every file of `views/fixtures/`, `views/source/outcomes.json` and `views/source/retention.json` without whitespace between tokens (`agenticspec-serve-fixtures/1`), with `sources_sha256`, the SHA-256 of one `<sha256>  <path>` line per file read. `ui panels` writes it after the panels; `ui panels --check` fails when its sources changed or it differs from a fresh one, so a change of `views/source/outcomes.json` or `views/source/retention.json` runs `task ui:panels` |

A panel is a `collection` of its view's rows: one column per field, the first field as row key,
an enum (the `state` among them) as a badge, a time as a timestamp. It takes a scope, `source`,
`architecture`, `part` and `instance`, which no read binds: the runtime that answers the read
narrows the rows. A view parameter is a required parameter of the panel. When events change the
view's rows, the panel takes them on the channel its page names (`channel`): it inserts or patches
a row when each event carries every field of the view, and re-reads the view otherwise.

`views/gallery/` draws the panels: `agenticspec ui generate` writes one Vue component per widget
(`src/generated/widgets/`, the same file for the same widget in any document), a page per block and
the navigation of the layers into `src/generated/` (`task ui:generate`, held by
`task check:generated`), and `src/fixtures.ts` answers every read from `views/fixtures/` and plays
its channel scripts in the browser, so the gallery needs no server (`?still` keeps it from playing).
A widget reads through the client of its scope: the adapter at `source`, else the app's own under
`/scopes/<architecture>[/<part>[/<instance>]]`. `task views:build` builds it into
`target/views/gallery`; `task check:views` runs its unit tests and its browser test.

## The runtime interface

`runtime.openapi.yaml` (OpenAPI 3.1) is what a host serving the panels answers: the adapter of the
runtime that admitted the architecture, at `{root}/scopes/{architecture_id}[/{part path}[/{instance}]]`.
The generated client calls exactly its operations (a test in `crates/agenticspec-ui` holds them
equal):

| request | wire |
|---|---|
| R1 read | `GET {source}/api/views/{view}?{params}` answers `{"rows": [...]}`, only the rows in scope: the row's `scope` field names the scope or one below it, or, for a row without one, the row's key or a field of it that holds an entity's identifier is the `entity_id` of a placement (`agentic.architecture.Placements`) to that part and copy. A view the source does not serve answers 404 `{"error": "view_not_served", "view": "<view>"}` |
| R2 feed | `GET {source}/api/channels/{channel}?{params}`, server-sent events with `event:` the qualified name, `data:` the event JSON and `id:` its cursor; a reconnect with `Last-Event-ID` gets exactly the events after it, in order; when the source no longer holds the events after that cursor it answers 410 `{"error": "cursor_expired", "cursor": "<c>"}` and no event, and the client rereads through R1 |
| R3 placements | R1 on `Placements`, `Parts`, `Reach`, `Revisions` and `Contracts` of the scope's architecture |
| R4 command | `POST {source}/api/commands/{command}` answers `{"row"}`, or 422 with the refusal's row (`error` its qualified name) |
| R5 action set | `GET {source}/api/actions` answers `[{command, allowed, grant_id?}]` for the signed-in principal; 404 when the source has none |
| R6 describe | `GET {source}/api/describe` answers `{architecture_id, name, revision_id, parts, ingress}`: each part R3 `Parts` lists at the scope with its `path`, its `instances` and the `views`, `commands` and `feeds` of the blocks of the ports it uses, each `{name, served}`, and the ingress with the `operations` the source answers; with `channels`, each channel that no longer holds its first events, `{name, retained_from, expired}`: the first cursor it holds and one whose reconnect is answered 410; 404 when the source has none |

Every request carries `Authorization: Bearer <token>` or the session cookie of the host's sign-in
(the client sends cookies, also to another origin); without them the answer is 401, with no row
and no `parts`, before anything is dispatched. An action that sends a command shows only while R5 of its scope
allows the command (and its own `visible`, which may read `actor.may(<command>)`); with no R5 every
action shows. Hiding is a convenience: R4 refuses what the grants do not allow.

A row or change signal that names no entity says where it belongs in a top-level `scope` field:
the scope id `{architecture_id}`, `{architecture_id}/{part path}` or
`{architecture_id}/{part path}/{instance}`. When it holds a scope of the architecture it decides over
the entity-id rule: the row is in scope at that scope and at every scope above it, so
`ws/team.lead` shows at `ws/team.lead` and at `ws`, not at `ws/team.worker` or at the copy
`ws/team.lead/2`. A source may add the field to any row, also where the view does not declare it.
A field of that name with any other value (a store's `scope: Part`) is the view's own and leaves the
entity-id rule in force. `ui serve`, the fixture source and `ui conform` all apply the rule.

A source that does not serve a view answers its read with 404 and
`{"error": "view_not_served", "view": "<view>"}`; `ui conform` counts that view as skipped, by its
name. Any other 404 of a view read fails.

`views/source/` is the fixture source: `source.json` holds the principals by token, the placements,
the parts of the architecture, the grants, the action class of each command (standing in for a
catalog of action classes), the answers of the commands, the first cursor a channel still holds
(`retained_from`: a reconnect from before it is answered 410) and what R6 describes (`describe`:
the ingress and the ports each part uses, as a contract binds them); with the panels' fixtures it
answers R1-R6 at a scope, as a local server in tests, and R1-R5 in the gallery
(`src/fixtures.ts`). `plan.json` is its conformance plan (`agenticspec-runtime-conformance/1`):
the scopes and their views, a channel, the cursor to resume from and a cursor the channel no
longer holds (`expired`), commands with their expected answer, and the principal's grants with an
input for each command R5 may hide.

```console
agenticspec ui conform                                   # against the fixture source
AGENTICSPEC_UI_TOKEN=<token> agenticspec ui conform --source http://127.0.0.1:7430 --plan <plan.json>
```

It checks scoped reads (a row out of scope or left out fails, named by view and key), resuming a
channel from a cursor, the 410 of a cursor it no longer holds (`R2 expired`, skipped when the plan
names none), the R3 views, the shape of an answer and a refusal, R5 against the grants (and R4
refusing what R5 hides), R6 at the architecture and at each scope of the plan (`R6 at <scope>`:
the parts are those R3 `Parts` lists there, every view, command and feed is one of the port
catalogue's, and no view marked served answers `view_not_served`; skipped on 404), and a request
without credentials. Plain `http://` only.

### Against an architecture, with no plan

`--architecture <file>` checks a running server against the default control plane of an
architecture instead of a plan: the parts, their pages and the views, commands and feeds of the
contract's `operator` ingress, derived as `agenticspec ui build` derives them (the contract from
`--contract`, else derived). It is the check a runtime runs against itself:

```console
AGENTICSPEC_UI_TOKEN=<token> agenticspec ui conform --architecture <architecture> --source <root>
agenticspec ui conform --architecture architectures/workstation.yaml   # against ui serve, started here
```

| check | holds when |
|---|---|
| `R1 <view>[?params] at <scope>` | each read of each part's page answers `{"rows": [...]}`, every row with the view's key first and no field the view does not declare |
| `R3 <view> at <architecture>` | the placement views answer rows of their shape |
| `R2 resume <channel> at <architecture>` | the level's channel sends events with an `id:`, a qualified name and JSON data, and a reconnect with `Last-Event-ID` gets exactly the events after it |
| `R6 at <scope>` | at the architecture and at each part, the description names the architecture, its parts are exactly the architecture's parts there (every part, or the part itself), every view, command and feed is one of the port catalogue's, and no view marked served answers `view_not_served` (skipped on 404) |
| `R2 expired <channel> at <architecture>` | for each channel whose retention R6 states, a reconnect from its `expired` cursor is answered 410 `cursor_expired` with no event, and one from its `retained_from` cursor streams (`R2 expired at <architecture>` skipped when R6 states none) |
| `R5 at <scope>` | the action set of the architecture and of each part is `[{command, allowed}]`, each allowed command naming its grant (skipped on 404) |
| `R4 allowed <command> at <scope>` | a command R5 allows is carried out, or refused by the model, never by the authority evaluator |
| `R4 withheld <command> at <scope>` | a command R5 withholds is refused with 422 and the refusal's row |
| `unauthenticated R1\|R2\|R4\|R5 …` | without credentials the answer is 401 with no row |

R4 posts the input `{}`, which a runtime's model refuses, so nothing changes. A row whose `scope`
names a scope outside the one read fails its R1 check, and so does an undeclared `scope` that is no
scope of the architecture. A view answered with `view_not_served` is a skipped check.

### Writes, and what the command prints

Every write (R4, in both modes) carries what a page served from the source sends: `Origin`, the
source's own origin (`http://host[:port]` of `--source`), so a source that accepts only same-origin
writes carries out the command. `--origin <url>` sends another origin, and `--header 'Name: value'`
(repeatable) adds a header to every write, such as the CSRF token such a source asks for:

```console
AGENTICSPEC_UI_TOKEN=<token> agenticspec ui conform --architecture <architecture> --source <root> \
  --header 'X-CSRF-Token: <token>'
```

A header the suite sets itself (`Host`, `Content-Type`, `Content-Length`, `Authorization`) or
`Origin` is refused with `header_invalid`, an origin that is not `scheme://host[:port]` with
`origin_invalid`.

When every check passes, the command prints the report: `source`, the counts `passed`, `failed`
and `skipped`, and `checks`, each `{name, status, detail}`. When a check fails it exits non-zero
with `conformance_failed` (the counts and one line per failed check) and prints every check on a
line of its own first, `passed|failed|skipped <name>: <detail>`. With `--json` it prints the report
instead, also when a check failed.

## Served on fixtures

`agenticspec ui serve <architecture> [--contract <file>] [--port <n>] [--fixtures <dir> | --sim <profile>]` serves
the operator UI of an architecture over its default control plane on fixtures, with no runtime
(port 7430 by default, 0 for a free one; 127.0.0.1 only). The fixtures are built into the binary
(`views/serve.fixtures.json`) and the contract is derived with the ports and KPI catalogue built
into it, so a released binary serves from any directory and reads no file but the architecture
and its nested documents:

```console
agenticspec ui serve architectures/workstation.yaml   # http://127.0.0.1:7430/
agenticspec ui serve workstation.yaml --fixtures my-fixtures/
```

When the contract gives a `ui` export to an ingress other than `operator`
(`architectures/workstation-ingress.yaml`: `user` and `operator`), each such ingress gets its own
UI, scoped to its interface (`agenticspec ui build --ingress <name>`), at `/ingress/<name>/`, and
its own plane below `/ingress/<name>/scopes/`; R5 there lists only that ingress's commands.

`--fixtures <dir>` answers from a directory instead: one `<view>.json` per view
(`{"view", "rows"}`), the channel scripts in `scripts/` (`{"channel", "events"}`), the scripted
outcomes in `outcomes.json` (`agenticspec-command-outcomes/1`) and the retention in
`retention.json` (`agenticspec-channel-retention/1`, as `views/source/retention.json`); the last
three may be absent. A
directory that cannot be read, holds no view fixture or a file that is not that JSON is refused
with `fixtures_unreadable`. `ui conform --architecture` without `--source` starts the server on
the built-in fixtures, or on those below `--root` when it is named.

`--sim <profile>` answers a simulator run instead of fixtures:

```console
agenticspec ui serve architectures/workstation.yaml --sim fields/coding/profiles/coding.yaml
```

The server simulates the architecture once at the values it is built with, under the profile, with
seed 1 for one simulated day, before it binds the port. The same files give the same run. It then
answers:

- R1: each view from the state the run's events left. An event's key field names its entity. The
  block command that emits the event says what it does: `creates` opens the entity in its initial
  state, `moves` moves it, `updates` keeps its state. A row holds the entity's identity, and its
  `state` when the view has that field. A row is shown at the architecture, at each part where an
  event of the entity happened, and at the copy that made it. A view the run says nothing about
  answers no rows.
- R2: the run's event log in order, the lines `sim run --events` writes. Each event is sent at the
  scopes of its part, carries its payload, and has its `seq` as its cursor.
- The Metrics page of `/control/`: the run's KPIs.

R4 records commands and answers `{"row": null}`, and R5 allows every command, as on fixtures. A
command does not change the run. `--sim` and `--fixtures` together are refused with
`sources_conflict`. A profile the simulator refuses is refused with `simulation_refused`.

| path | answers |
|---|---|
| `/` | the operator app `agenticspec ui build` writes for the architecture, its `config.json` with `api_base` `/ingress/operator`; the page sets the session cookie |
| `/control/` | the control-plane UI `agenticspec ui build --control-plane` writes for the architecture: the same app with the pages across parts (Inbox, Activity, Operations, Metrics, Architecture, Events) and tiles on the overview, reading the same interface; `/control` redirects here |
| `/ingress/operator/scopes/{scope}/api/views/{view}` | R1: the rows of the fixture of each view of the plane (`views/fixtures/<view>.json`), at every scope; with `--sim`, the rows the run left, at the scopes of their parts. A row whose `scope` names a scope of the architecture only there and above, on fixtures and with `--sim`. Every view of the plane is served, so never `view_not_served` |
| `/ingress/operator/scopes/{scope}/api/channels/{channel}` | R2: a level's channel plays every script of `views/fixtures/scripts/` in turn, a block's channel its own, each event the operator ingress carries, the cursor its position; a reconnect with `Last-Event-ID` gets the events after it; with `--sim`, a level's channel replays the run's event log, a block's channel the events of its domain, the cursor each event's `seq`. An event whose data names its `scope` only there and above, with the same cursor at every scope. On fixtures, `views/source/retention.json` (`agenticspec-channel-retention/1`, `retained_from`) names per channel the cursor of the first event it still holds: the events before it are not sent, and a reconnect from a cursor before the one ahead of it is answered 410 `{"error": "cursor_expired", "cursor": "<c>"}` with no event. The retention is the channel's as served, never a script's: a level's channel joins every script under one cursor, so its `retained_from` counts in that cursor. The built-in fixtures keep `harness` from cursor 4 on; `--sim` holds every event |
| `/ingress/operator/scopes/{scope}/api/describe` | R6: the architecture served (`revision_id` empty: no revision runs), every part of the plane at the architecture or the part itself at a part's scope, with its copies and the views, commands and feeds of the blocks of the ports the contract binds to it, each `served` as R1, R4 and R2 answer it here; the ingress with every operation; and `channels`, the retention of each channel that no longer holds its first events |
| `/ingress/operator/scopes/{scope}/api/commands/{command}` | R4: records the command and answers the outcome `views/source/outcomes.json` scripts for it (per command, optionally per input, the accepted row or the refusal's row with 422), `{"row": null}` when none does |
| `/ingress/operator/scopes/{scope}/api/actions` | R5: every command of the plane, allowed |
| `/ingress/{ingress}/` | the app of an ingress with a `ui` export, its `config.json` with `api_base` `/ingress/{ingress}` and `ingress` its name; `/ingress/{ingress}` redirects here. The operator app is always here as well as at `/`; another ingress's app is served when the contract gives that ingress a `ui` export |
| `/ingress/{ingress}/scopes/{scope}/api/...` | R1, R2, R4, R5 and R6 of that ingress's plane, as above for the operator: only the views, commands and feeds of its interface; an ingress with no UI is `NoSuchIngress` |
| `/fixture/commands` | the commands recorded so far, `[{ingress, scope, command, input, status}]` |

Every request of the interface carries the token, as `Authorization: Bearer <token>` or the
session cookie; the token is `AGENTICSPEC_UI_TOKEN`, else a new one printed at start. A request to
a `Host` other than `127.0.0.1` or `localhost` is refused.
