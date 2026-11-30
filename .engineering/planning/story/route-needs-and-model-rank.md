---
format: aep.planning-md/3
id: story:route-needs-and-model-rank
kind: story
status: implemented
title: A model policy's sub-agent route and a process's route need
relations:
- decomposes: epic:building-blocks
- informed_by: story:block-remainders
scope:
- confidence: cited
  path: blocks/4-agent/harness.yaml
- confidence: cited
  path: blocks/5-work/process.yaml
- confidence: cited
  path: blocks/5-work/work.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/ports.json
- confidence: cited
  path: blocks/scenarios/harness
- confidence: cited
  path: blocks/scenarios/work
- confidence: inferred
  path: docs/blocks/4-agent/harness.md
- confidence: inferred
  path: docs/blocks/5-work/process.md
- confidence: inferred
  path: docs/blocks/5-work/work.md
- confidence: inferred
  path: ui/views
revision: 11
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:40Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T10:26:23Z", actor: "human:operator", revision: 10}
- {from: "active", to: "implemented", at: "2026-11-30T14:19:42Z", actor: "human:operator", revision: 11, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R148 (adopter's R13, G6, G11): an adopter modelling an operations setup, read against main
658f9d7. A route states its auth kind and billing (including self-hosted); a process states which
route it needs or that it needs none; a session has a model policy with a ceiling that refuses a
model above it. Example: sub-agents default to a mid model, code work uses the top allowed model,
nothing above it; a run whose programs all have budget 0 takes no route.

What batch p already covers, not repeated here:

- A route's auth and billing: `agentic.model.RouteAuth [None, ApiKey, OAuthToken, CloudIdentity]`
  and `RouteBilling [PerToken, Subscription, ComputeTime, Free]` on `Route`
  (`blocks/2-intelligence/model.yaml:37-55`, `:184-187`; scenario
  `blocks/scenarios/model/route-auth-and-billing.yaml`, `story:block-remainders` M23).
- Self-hosted billing: a model part with `hosting: local` and `billing: none`
  (`blocks/settings.yaml:59-60`) is a server on the owner's own machine, paid nothing per call;
  a route to it has `RouteBilling.Free`. A third `self_hosted` value would say the same.
- Model ranks and a policy with a ceiling: `agentic.harness.RankedRoute`, `ModelPolicy` (routes
  with ranks, `ceiling_route`), `RegisterModelPolicy` refusing a ceiling it does not rank
  (`CeilingNotRanked`), and `RequestRoute` refusing a route above the ceiling
  (`RouteAboveCeiling`) or not ranked (`RouteNotInPolicy`) (`blocks/4-agent/harness.yaml:78-150`,
  `:828-858`, `:1076-1158`; scenario `blocks/scenarios/harness/model-policy-ceiling.yaml`, M27).
  `requested_route` is checked there.
- A policy per task kind: the blocks have no task kind; a runtime opens a session for code work
  under its own policy (say `code`, ceiling the top allowed route) and others under `standard`.
  Each is one `ModelPolicy` row, so this needs nothing new.

What remains:

- A policy names no route for the sub-agents of its sessions ("sub-agents default to a mid
  model").
- A process names no route need: `agentic.process.Process` holds a name, a version, a source
  digest and its outcome names (`blocks/5-work/process.yaml:14-44`), and `StartRun` takes any
  `route_id` (`blocks/5-work/work.yaml:859-925`).

## Outcome

- `agentic.harness.ModelPolicy` gains `sub_agent_route: Optional<agentic.shared.RouteId>`: the
  route a sub-agent of a session under the policy takes when its spawn names none. The harness
  applies it, as it applies the policy's routes to turns; no spawn reads it (below).
  - `RegisterModelPolicy` takes it as an optional input and sets it in `registered`.
  - Two new outcomes, both input-only `when:` after `ceiling-not-ranked`:
    - `sub-agent-route-not-ranked`: over
      `all: [defined(sub_agent_route), forall r in routes: r.route_id != input.sub_agent_route]`;
      new error `SubAgentRouteNotRanked` (field `sub_agent_route`);
    - `sub-agent-route-above-ceiling`: over `defined(sub_agent_route)` and a route of `routes`
      with that id whose rank is above the rank of the route with id `input.ceiling_route`, the
      form of `RequestRoute`'s `route-above-ceiling` read from the input; new error
      `SubAgentRouteAboveCeiling` (field `sub_agent_route`).
  - `ModelPolicyRegistered` and the `ModelPolicies` view gain `sub_agent_route`.
- The route need of a process, as two fields of `agentic.process.Process` rather than a
  `ProcessRoute` entity (a process has one need):
  - `needs_model: Boolean`, false for a process whose steps make no model call, and
    `route_id: Optional<agentic.shared.RouteId>`, the route its runs take (relation `references`
    `agentic.model.Route`, layer 2).
  - `PublishProcess` takes `needs_model: Optional<Boolean>` and `route_id` as optional inputs and
    sets `needs_model: {input: needs_model, else: true}` and `route_id`. It refuses a route on a
    process that needs no model: outcome `route-without-model`, input-only `when:` over
    `all: [defined(needs_model), needs_model == false, defined(route_id)]`, declared first; new
    error `agentic.process.RouteForModelFreeProcess` (field `process_id`).
  - `ProcessPublished` and the `Processes` view gain both fields.
  - The request's example "a run whose programs all have budget 0 takes no route" is this field:
    the publisher states `needs_model: false` for such a process, and `StartRun` then refuses a
    route for its runs (below). ESS cannot derive it from the steps: a `Process` holds no steps
    (`process.yaml:14-44`), a run's steps are recorded only after they ended (`RecordStep`,
    `work.yaml:1057-1131`), so at `StartRun` there is no step to read, and no block holds a model
    budget per program.
- `agentic.work.StartRun` reads the process it names through its `process_id` input:
  - `no-such-process` (`when_related` via `input.process_id`, `exists: false`), declared after
    `no-such-assignment` with the other existence checks; the existing error
    `agentic.work.UnknownProcess`;
  - `process-needs-no-model` (predicate `all: [needs_model == false, defined(input.route_id)]`)
    and `not-the-process-route` (predicate
    `all: [defined(route_id), defined(input.route_id), route_id != input.route_id]`), declared
    after `assignment-not-active` and before `run-open`; new errors
    `agentic.work.ProcessNeedsNoModel` and `agentic.work.NotTheProcessRoute` (field `process_id`).
  - A run that names no process is not checked, as today.

`ess specify validate --strict-requires` (0.99.22) accepted each of these guards on a copy of the
blocks: `StartRun` creates its run, so it reads the process beside the assignment.

## Scope

- `blocks/4-agent/harness.yaml`: the field, input, outcomes, errors, event field and view field
  above.
- `blocks/5-work/process.yaml`: the fields, relation, inputs, outcome, error, event fields and view
  fields above.
- `blocks/5-work/work.yaml`: the three `StartRun` outcomes and two errors.
- Authored scenarios under `blocks/scenarios/harness` and `blocks/scenarios/work`, listed in
  `blocks/ess-inputs.yaml`.
- Generated files through `task docs:generate` (`docs/blocks/4-agent/harness.md`,
  `docs/blocks/5-work/process.md`, `docs/blocks/5-work/work.md`, `blocks/ports.json`, `ui/views`).

## Shared surfaces

- `blocks/5-work/work.yaml` is in the scope of `story:run-step-terms` (`EndRun`, `RecordStep`),
  `story:block-remainders` (M22) and `story:guard-readings-and-model-hold` (`RecordStep`). This
  story changes only `StartRun`, which none of them changes, and reads none of their fields; no
  edge, whichever lands second rebases.
- `needs_model` is a process's need; `story:guard-readings-and-model-hold` calls a step of kind
  `Agent` a model step. Neither reads the other.
- `blocks/ess-inputs.yaml`: this story and `story:guard-readings-and-model-hold` both add
  `scenarios/work/*` entries. This story inserts its work entries directly after
  `scenarios/work/run-capped-by-budget.yaml` and its harness entries directly after
  `scenarios/harness/classifier-mode-decides.yaml`; `story:guard-readings-and-model-hold` inserts
  its work entries directly after `scenarios/work/run-ends-with-declared-outcome.yaml`. The two
  hunks do not touch; no edge.

## Not in this story

- Holding a sub-agent's requested route to its policy's ceiling at `SpawnSubAgent`
  (`ess-blocker:one-related-row`). The guard reads the policy through the parent session's
  `model_policy_id`, a field of another related row; ESS reads a related row by the input or the
  subject only (`harness.yaml:48-52`). `RequestRoute` holds it once the sub-agent is open.
- `SpawnSubAgent` setting `requested_route` from the policy's `sub_agent_route` when the spawn
  names none: the same second hop. The harness applies the default.
- A route auth or billing value beyond `RouteAuth` and `RouteBilling`, and a `self_hosted` billing
  setting of a model part (covered above).
- A task kind in the blocks, and a policy keyed by it.
- Checking that a run's `process_id` is the process of its task (the UNMAPPED at
  `work.yaml:201-202`).
- The simulator reading a process's route need.

## Acceptance

ESS checks a scenario's views once, after its whole timeline. A step item below is that step's
outcome, error or event; a view item holds at the end of its scenario. Steps 1-5 of each harness
scenario are steps 1-5 of `blocks/scenarios/harness/model-policy-ceiling.yaml` (a principal, an
agent revision, a harness, a permission mode, on 2026-11-30 from 09:00:00Z); routes
`00000000-0000-4000-8000-0000000027d1` (small), `...27d2` (medium), `...27d3` (large). Steps 1-3 of
each work scenario are steps 1-3 of `blocks/scenarios/work/run-records-steps.yaml` (a principal,
an agent, revision `00000000-0000-4000-8000-00000000e001`), on 2026-12-01 from 09:00:00Z.

1. Scenario `sub-agent-route` (6 `RegisterModelPolicy` `00000000-0000-4000-8000-0000000027e3`
   name `unranked`, routes small 1 and medium 2, ceiling medium, sub_agent_route
   `...27d9`; 7 `RegisterModelPolicy` `...27e4` name `above`, routes small 1, medium 2, large 3,
   ceiling medium, sub_agent_route large; 8 `RegisterModelPolicy` `...27e1` name `standard`,
   routes small 1, medium 2, large 3, ceiling medium, sub_agent_route small), step 6: refused
   `SubAgentRouteNotRanked`.
2. Same scenario, step 7: refused `SubAgentRouteAboveCeiling`.
3. Same scenario, step 8: outcome `registered`.
4. Same scenario, step 8: event `ModelPolicyRegistered` with
   `sub_agent_route: 00000000-0000-4000-8000-0000000027d1`.
5. At the end of `sub-agent-route`: the `ModelPolicies` row of `...27e1` has
   `sub_agent_route: 00000000-0000-4000-8000-0000000027d1`.
6. Scenario `sub-agent-route-optional` (6 `RegisterModelPolicy` `...27e5` name `open`, routes
   small 1, ceiling small, no sub_agent_route), step 6: outcome `registered`.
7. At the end of `sub-agent-route-optional`: the `ModelPolicies` view, which holds that one
   policy, satisfies `not defined(sub_agent_route)`.
8. Scenario `model-free-process` (4 `PublishProcess` `00000000-0000-4000-8000-00000000c101` name
   `cleanup`, version 1, needs_model false, route_id `00000000-0000-4000-8000-00000000b001`; 5 the
   same without route_id; 6 `CreateTask` on `...c101`; 7 `OfferAssignment`
   `00000000-0000-4000-8000-00000000d101` to revision `...e001`; 8 `ActivateAssignment`; 9
   `StartRun` on `...d101` with process_id `...c101`, route_id `...b001`; 10 `StartRun` on
   `...d101` with process_id `...c101`, no route_id), step 4: refused `RouteForModelFreeProcess`.
9. Same scenario, step 5: outcome `published`.
10. Same scenario, step 9: refused `ProcessNeedsNoModel`.
11. Same scenario, step 10: outcome `started`.
12. At the end of `model-free-process`: the `Processes` row of `...c101` has `needs_model: false`.
13. At the end of `model-free-process`: the `Runs` view, which holds that one run, satisfies
    `not defined(route_id)`.
14. Scenario `process-route` (4 `PublishProcess` `00000000-0000-4000-8000-00000000c102` name
    `review`, version 1, route_id `00000000-0000-4000-8000-00000000b002`; 5 `CreateTask` on
    `...c102`; 6 `OfferAssignment` `00000000-0000-4000-8000-00000000d102`; 7
    `ActivateAssignment`; 8 `StartRun` on `...d102` with process_id
    `00000000-0000-4000-8000-00000000c1ff`, never published; 9 `StartRun` with process_id
    `...c102`, route_id `00000000-0000-4000-8000-00000000b003`; 10 `StartRun` with process_id
    `...c102`, route_id `...b002`), step 8: refused `UnknownProcess`.
15. Same scenario, step 9: refused `NotTheProcessRoute`.
16. Same scenario, step 10: outcome `started`.
17. At the end of `process-route`: the `Processes` row of `...c102` has `needs_model: true`.
18. At the end of `process-route`: the `Processes` row of `...c102` has
    `route_id: 00000000-0000-4000-8000-00000000b002`.
19. At the end of `process-route`: the `Runs` row has
    `route_id: 00000000-0000-4000-8000-00000000b002`.
20. `task check:blocks` passes (it runs `ess specify validate --path blocks --strict-requires`),
    with `model-policy-ceiling`, `run-records-steps` and the other work scenarios unchanged.
21. The test step: no test over 60 s, the step within 120 s.
