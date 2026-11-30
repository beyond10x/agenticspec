# Getting started

## Install

Each [release](https://github.com/beyond10x/agenticspec/releases) carries the binary for Linux
(x86_64 and aarch64, static or for glibc), macOS (Apple silicon and Intel) and Windows (x86_64),
one archive per platform, with `SHA256SUMS` to check it against.

With a Rust toolchain, install the binary from the repository instead:

```console
cargo install --locked --git https://github.com/beyond10x/agenticspec agenticspec
```

## Fill the store

```console
agenticspec sync
```

This reads every Claude Code session with a file changed in the last 72 hours and writes it to the
store. It prints how many sessions it read, lifted and skipped. The first run reads everything in
the window. Later runs only read what changed.

Choose another window or another transcript directory:

```console
agenticspec sync --since-hours 168
agenticspec sync --root /path/to/projects
```

You rarely need to run `sync` yourself. `analyze`, `kpi`, `query`, `mine`, `procedure` and `serve`
sync first.

## Open the dashboard

```console
agenticspec serve
```

Open http://127.0.0.1:7420/. The server listens on 127.0.0.1 only and syncs every 5 seconds, so
running sessions show up while they work. Use `--port` to pick another port.

The live UI is a web app that is built from a checkout of the repository with `task ui:build`,
which needs Node.js 22 and npm.
`serve` finds it in `target/ui/www` beside the binary, in the directory named by
`AGENTICSPEC_UI_DIR`, or in `ui/` inside the state directory. Without it, `serve` still answers the
data endpoints and says the UI is not built.

## Write a dashboard file

```console
agenticspec analyze --out sessions.html
```

This writes one self-contained HTML file: the KPIs of the window and each session. Without `--out`
it writes `agenticspec-dashboard.html` beside the store, so a run inside a checkout leaves nothing
there. The file contains your session titles, so keep it out of repositories you publish.

## Where your data lives

| what | where |
|---|---|
| transcripts read | `~/.claude/projects`, or `--root` |
| the store | `$XDG_DATA_HOME/agenticspec/sessions.db`, else `~/.local/share/agenticspec/sessions.db` |
| another store | `--state-dir <dir>` on any command keeps the store in `<dir>/sessions.db` |
| the dashboard file | `agenticspec-dashboard.html` beside the store, unless `analyze --out` names another |

A new version of agenticspec may change what the store holds. It then empties the store and fills
it again on the next sync.

A store from before the name agenticspec, in `~/.local/share/agentspec/` or
`~/.local/share/sessionspec/`, is moved to `~/.local/share/agenticspec/` the first time
agenticspec opens it.

## Common options

`sync`, `serve`, `analyze`, `kpi`, `query`, `mine` and `procedure` take these:

| option | effect |
|---|---|
| `--since-hours <n>` | the window: from `n` hours ago until now, 72 by default |
| `--root <dir>` | the Claude Code projects directory |
| `--state-dir <dir>` | the directory of the store |
| `--output json` | print the result as JSON |

## Sessions that act for you

Some setups let one agent session type into another on your behalf. Name those sessions so their
messages count as yours:

```console
export AGENTICSPEC_DELEGATES=operator,night-shift
```

A message from a named session counts as a delegate's prompt, not a peer session's. A message that
says it was sent on someone's order also counts as a delegate's.

The older names `AGENTSPEC_DELEGATES` and `SESSIONSPEC_DELEGATES` are still read when
`AGENTICSPEC_DELEGATES` is not set.

## Check an architecture

`agenticspec sim check <architecture.yaml>` checks an architecture document against the building
blocks. It exits 0 and prints the architecture with its counts of parts and links, the KPIs of the
architecture as a whole, the parts it cannot lose (`single_points`), the architectures it nests and
the count of its ingresses, or exits 1 and names each refusal on standard error.

The rules are the refusals of the architecture block that a document can write
(`design/building-blocks.md`, "An architecture document", lists them). Two of them hold only in an
architecture that has a principal part; one with none is made to be nested, and the architecture
that nests it links to its border:

- `not_reached_by_principal`: a part on the border that no principal part links to and no link
  carrying `grant` reaches (an authority part that holds a principal's grant reaches the part it
  permits);
- `question_without_answerer`: a `question` link to an agent that acts for no principal and has no
  `question` link of its own to a principal part, to which it would forward what it cannot answer.
  The same rule refuses a `question` link to a part that is neither a principal nor an agent, in
  any architecture.

Every key of a part other than `block` is a setting, and the part's block declares which settings
it takes and of what type: the "Settings" section of each block page lists them with type, unit and
default. The check refuses a setting the block does not declare (`setting_unknown`) and a value
outside its type or range (`setting_invalid`, for example `capacity: many` on a pool), each naming
the part, the setting and what was expected. A setting marked `required` has no default and the part
must name it: a pool names its `capacity` and its `job_limit` (the time limit of every claim on
it), and a part without one is refused (`setting_invalid`). A question part names its `default`
and `default_after` together or not at all: without both its questions never take a default and
wait until answered, and one without the other is refused (`setting_invalid`). A workspace's `kind` is `checkout`, `scratch_copy` or `worktree`. A setting whose values are a block's own enum takes
the word (`sharing: shared_read_only`) or the variant as the block writes it (`SharedReadOnly`);
both are one value, and what the simulator, the contract and the deployment bundle write carries
the word. A `model_share` names only model parts the part reaches over `model_call`, and gives at
least one of them a share above 0.

What no setting of the block types goes into the part's `notes`, a map with free keys and values
that every part may carry. The check takes any map there as written, and the simulator, the search
and the contract never read it. A channel's file, path or audience, or the model and use of an
agent, are notes, for example:

```yaml
parts:
  inbox:
    block: channel
    kind: screen
    notes: { path: /inbox, audience: owner }
  writer:
    block: agent
    notes: { model: small, use: drafts }
```

The typed settings include a channel of kind `screen` (a page of a user interface), a pool of kind
`queue` with its `order`, a model's `hosting` and `billing` (where its price comes from), a spend
cap on an authority or a runtime (`per_day_usd`, `per_month_usd`, and `route`, what happens at the
cap), a spend cap per run (`per_run_usd` on a runtime or a budget, `max_cost` on an agent, in USD),
and a question part's `default` and `default_after`.

A run that has spent its cap makes no further model call and ends without its task. The result
then reports `runs_capped`, the runs a cap ended, in its KPIs and for each capped part; a result
of an architecture without such a cap has no `runs_capped`. A budget's `per_run_usd` holds for
the runs of every part its `grant` link ends at, and of every part whose model calls pass the
gateway or model it ends at. Where several caps hold for a run, the smallest one applies.

A nested architecture can be off for part of a run. Its part names `active`, the windows of the
run it works in, and `handback`, where its tasks go while it is off: a part of the architecture
that nests it, outside the nested one, or a border part of another nested architecture. Here
`alpha` is off from hour 4 to hour 8 and `beta`'s lead takes its tasks:

```yaml
parts:
  alpha:
    block: architecture
    ref: crew.yaml
    digest: sha256:…
    active: [{ until: 4h }, { from: 8h }]
    handback: beta.lead
  beta: { block: architecture, ref: crew.yaml, digest: sha256:… }
```

While it is off, its parts take no task, and what they hold or have queued, and every task sent to
them, goes to the hand-back part. The check refuses a hand-back part that is not a part of the
outer architecture or is inside the nested one, and either setting without the other
(`setting_invalid`). A run of such an architecture reports `handed_back` and `tasks_open`, the tasks
still held when it ends: when no task is lost, `tasks_arrived` is `tasks_done` plus `tasks_open`.

With `--json` it prints one JSON document on standard output, also when it refuses the
architecture, for a program to read. The exit code stays the same. A file it cannot read prints
no document.

```console
$ agenticspec sim check --json broken.yaml
{"architecture":"broken","counts":{"acts_for_not_principal":0,…,"unknown_link_parts":1,"unreachable_parts":0},"format":"agenticspec-check/1","links":1,"parts":1,"valid":false,"violations":[{"gate":true,"link":0,"message":"link 0 names a part that does not exist","part":"nobody","rule":"unknown_link_parts","subject":"you->nobody:prompt"}]}
```

| field | what |
|---|---|
| `format` | `agenticspec-check/1` |
| `architecture`, `parts`, `links` | the architecture's name and its counts of parts and links |
| `valid` | `true` when no violation is of a gate rule |
| `violations` | every violation, sorted by rule, subject, part, link and message |
| `counts` | the number of violations of every rule of the check, 0 included |
| `kpis`, `single_points`, `nested`, `ingresses` | only when the architecture is accepted: what `sim check` prints without `--json` |

Each violation has:

| field | what |
|---|---|
| `rule` | the rule, for example `unknown_link_parts` |
| `gate` | `true` when the rule refuses the architecture, `false` when it only warns; every rule of the check is a gate |
| `subject` | the part, or the link as `<from>-><to>:<carries>` |
| `part` | the part the violation names; for a link, the end at fault |
| `link` | for a link, its index in `links`, counted from 0 |
| `message` | what is wrong, in words |

Keys are sorted, so the same document gives the same bytes on every run.

## Score an architecture

`agenticspec sim score` simulates an architecture document once, as written, and prints its KPIs
as one line of JSON on standard output. It is the call a search tool makes for each candidate: the
fixed arguments first, the document's path last.

```console
$ agenticspec sim score --profile fields/coding/profiles/coding.yaml --seed 7 -- architectures/solo.yaml
{"kpis":{"acts_for_without_part":0.0,"agent_time_cost_usd":24.0,…,"tasks_done":18.0,…},"per_part":{"agent":{…},"model":{"calls":2250.0,…},"owner":{"away_seconds":3600.0,…}}}
```

- `--profile <file>`: the behaviour profile. Required.
- `--seed <n>`: the seed of the run, 0 when absent.
- `--horizon <duration>`: the simulated time, one day when absent.
- `--batch`: answer a list, also for one document.
- The documents follow `--`. One document may also be given without `--`, as the last argument.

The command runs in the directory of the repository (it reads `blocks/ports.json` and
`kpis/catalogue.yaml` for a document with `ingress:` or `requirements:`), reads no standard input
and makes no network call. A marked place `{value, vary}` is simulated at its `value`: there is no
search over `vary`. The KPIs equal what `sim run` reports as `baseline` for an experiment over the
same architecture and profile with `seed: <n>` and `seeds: 1`. The same document and arguments give
the same bytes on every run.

The answer of one document:

| pointer | what |
|---|---|
| `/kpis` | `{<id>: <number>}`: every KPI `sim run` reports for a variant, the simulator's, the gate counts of the check and the KPIs of the architecture as a whole, by their ids in `kpis/catalogue.yaml`; a count of the simulator or a gate count of the check that the catalogue does not list (`tasks_arrived`, `tokens_input`, `setting_unknown`, ...) keeps the name `sim run` gives it |
| `/per_part` | `{<part>: {<id>: <number>}}`: the KPIs the simulator reports per part; a part that a trigger wakes and that an `order` or `run` link also hands tasks splits its `tasks_started` into `tasks_started_woken` and `tasks_started_handed` |
| `/error` | instead of the two above, for a refused document: `{"code": <code>, "message": <text>}` |

| exit | when | standard output |
|---|---|---|
| 0 | scored, or a batch answered | the answer |
| 3 | the document is refused: `document_unreadable`, `architecture_refused` (every refusal of `sim check`, with the same message), `ports_unreadable`, `kpis_unreadable` or `simulation_refused` | `{"error": …}` |
| 1 | the fixed arguments are refused: `profile_refused`, `horizon_invalid` | `{"error": …}` |
| 2 | the arguments do not parse, or no document is given (`documents_missing`) | nothing |

The refusal is also named on standard error, as by every other command.

With `--batch`, or with more than one document, it answers `{"results": [...]}`: one entry per
path in the order given, each the same bytes as the answer of that path alone, a refused document
as an entry holding its `error`. A batch exits 0 when every entry is answered, refused or not; a
refusal of the fixed arguments refuses the whole batch with exit 1. The documents of a batch are
simulated one after another, the profile read once; keep a batch to 64 documents or fewer, so one
call stays within a search tool's deadline.

A search tool that reads a pack manifest names the command like this (the profile, seed and limit
are yours to choose):

```yaml
tool:
  run: [agenticspec]
  verbs:
    simulate:
      args: [sim, score, --profile, fields/coding/profiles/coding.yaml, --seed, "7", --]
      exit: [0, 3]
      at: ""
      error: /error/message
      kpis: { at: /kpis, value: "" }
      per_part: { at: /per_part, value: "" }
      batch:
        args: [sim, score, --profile, fields/coding/profiles/coding.yaml, --seed, "7", --batch, --]
        at: /results
        limit: 64
```

`kpis.at` and `per_part.at` point into the answer of one document; `value` is the pointer into
each KPI's entry, empty because each entry is the number itself. The batch's `args` replace the
single `args` and are followed by every path of the batch; each entry under `/results` is read like
the answer of one document.

## Try a trigger before it starts anything

`agenticspec sim triggers --dry-run` lists the firings each trigger of an architecture would make
over the inputs the profile's load generates in a window, and starts none of them. Use it after you
add or change a trigger, to see when it would fire, for what, and which agent it would wake.

```console
$ agenticspec sim triggers architectures/scheduled-loops.yaml --profile fields/coding/profiles/coding.yaml --horizon 3h --dry-run
{"architecture":"scheduled-loops","firings":[{"at_seconds":0,"reaction":"wake","subject":"tick 1 of clock","targets":["triager"],"trigger":"triage"},…],"horizon_seconds":10800,"seed":1,"started":0,"triggers":[…]}
```

- `--profile <file>`: the behaviour profile whose load makes the inputs. Required.
- `--dry-run`: list the firings and start none. Required; without it the command is refused
  (`dry_run_required`).
- `--seed <n>`: the seed of the run, 1 when absent.
- `--horizon <duration>`: the window, from the start of the run; one day when absent.

A trigger fires in the dry run as it would in a run: on each tick of its schedule, on each post
its channel receives, or on each event it waits for. Its firing starts no run, so the agents it
wakes do no work, and the events their work would make (a task done, a question asked) fire no
other trigger. Work that no trigger starts goes on as usual.

| pointer | what |
|---|---|
| `/firings` | each firing in the order it would happen: `trigger`, `at_seconds`, `subject` (`tick 2 of clock`, `post 0 on inbox`, `task_arrived 3`), `reaction` (`wake`) and `targets`, the agent parts it would wake |
| `/triggers` | each trigger part: its `source`, `reaction`, `targets`, how many `firings` it would make and how many runs they `started`, 0 |
| `/started` | the runs all firings started: 0 |

The building blocks have the same dry run: `agentic.trigger.DryRunTrigger` records the firings a
trigger would make for the subjects its condition holds for now, and the view
`agentic.trigger.DryRuns` shows them; it records no firing and starts no run.
