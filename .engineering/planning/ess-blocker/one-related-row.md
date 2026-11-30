---
format: aep.planning-md/3
id: ess-blocker:one-related-row
kind: ess-blocker
status: open
title: ESS reads one related row in a command that addresses a subject
relations:
- blocks: story:proposal-terms
- blocks: story:route-needs-and-model-rank
revision: 2
---
## What is blocked

An ESS command that addresses a subject reads one related row beside its subject guards; a second
is refused (ESS-COMMAND-004, "a command reads one related row"). The blocks note it at
`packs/source-control/blocks/change.yaml:652-654` (the merger as a registered principal beside the
grant), `blocks/7-collaboration/trigger.yaml:646-649` (a subscription beside the schedule) and
`blocks/9-composition/architecture.yaml:1203-1207`.

Stories it stops, in part:

- `story:proposal-terms` (R147): refusing `MergeChangeRequest` while a change request named in
  `depends_on` is not merged. The merge already reads its one related row, the grant
  (`merged_under`); `depends_on` is recorded and shown, and a checker reads it.
- `story:route-needs-and-model-rank` (R148), two parts of `SpawnSubAgent`, each a second hop
  through the parent session's `model_policy_id` to its `ModelPolicy`:
  - holding a sub-agent's requested route to its policy's ceiling at the spawn; `RequestRoute`
    holds it once the sub-agent is open;
  - setting `requested_route` from the policy's `sub_agent_route` when the spawn names none; the
    harness applies the default.

Clears when an ESS release accepts a second related row in a command that addresses a subject;
routed to ESS by the owner's operator.
