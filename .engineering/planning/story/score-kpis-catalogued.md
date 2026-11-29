---
format: aep.planning-md/3
id: story:score-kpis-catalogued
kind: story
status: implemented
title: Every id sim score emits is catalogued with a direction or listed as a count
relations:
- decomposes: epic:simulator-and-search
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T00:44:20Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T00:44:20Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T00:44:20Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Every KPI id that `agenticspec sim score` emits is either an entry of `kpis/catalogue.yaml` with a
`direction` (and `gate`), or is named in one committed list of ids that are counts and no KPI (not
for a search to optimise). A search that reads the catalogue (metaspec reads `direction`; an id
with no entry counts as direction none) gets a direction for every id it should optimise.

## Scope

- `kpis/catalogue.yaml` (`agenticspec-kpis/1`, 142 entries at 340e013): new entries for the ids
  `sim score` emits that are KPIs. Known at batch 7: 32 ids are missing, 21 simulation counts (for
  example `tasks_arrived`) and 11 gate counts (for example `setting_unknown`).
- `sim score` code: `crates/agenticspec-sim/src/` (find the emitter, `score`), and the place the
  catalogue is read (`kpis` reader; the catalog digest and docs pages that read the catalogue:
  `task catalog:generate`, `task docs:generate`, `docs/kpis-catalogue.md`).
- A test in `crates/agenticspec-sim/tests/cases/` that runs `sim score` (or its library function)
  on one committed architecture and fails on an emitted id that is neither catalogued nor in the
  list of non-KPI counts; and fails on a listed id that is also catalogued.

## Acceptance

- Failing first: the test above, red on main (names the 32 ids).
- Each new entry has `id, block, kind, unit, summary, how, direction, gate, reads, status, source`
  as the existing ones; `status` says `simulated` (or the value the format uses for a KPI the
  simulator computes) and `source` names the simulator code.
- A gate count (a refusal counted) is `direction: lower`, `gate: true` when a search must hold it
  at 0. A flow count (`tasks_arrived`) that is load, not outcome, goes into the non-KPI list.
- The KPI catalogue page of the docs site lists the new entries; `task check` green.

## Not in scope

Changing what `sim score` emits or how it computes it; metaspec's reader.

## Delivered

In batch 9 (integration/2026-11-29-c, PR #51, merge 0e5f242).
