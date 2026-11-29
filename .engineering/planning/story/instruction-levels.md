---
format: aep.planning-md/3
id: story:instruction-levels
kind: story
status: proposed
title: Instruction items with a user-global level, a rank and a revision rule
relations:
- decomposes: epic:building-blocks
- informed_by: story:block-remainders
scope:
- confidence: cited
  path: blocks/3-capability/knowledge.yaml
- confidence: cited
  path: blocks/scenarios/knowledge
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:40Z", actor: "human:operator", revision: 2}
---
## Problem

R149 (adopter's R14, G12, G17, G36): an adopter modelling an operations setup, read against main
658f9d7. A session name is held by one open session at a time; a classifier decides in a session's
permission mode; instruction items have a user-global level above organization, a rank, and a rule
of who may revise them with whose approval, exempting a session's main thread but not its
sub-agents. Example: a second session opening under the operator's name is refused; mode `auto` is
decided by classifier X; the user-global instruction file is revised only by the operator's main
thread after the owner approves that exact change.

- `OpenSession` refuses no name in use (`blocks/4-agent/harness.yaml:759-820`).
- The mode is a name and a summary (`harness.yaml:137`).
- `KnowledgeScope` is `[Organization, Repository]` (`blocks/3-capability/knowledge.yaml:24-26`).

`story:block-remainders` M27 takes the unique session name (`NameInUse`) and the classifier mode;
this story takes the instruction levels.

## Outcome

- `KnowledgeScope.UserGlobal`.
- `KnowledgeItem.rank`, `editor_session`, `main_thread_only`, `approval_of: Optional<Digest>`.
- `ReviseKnowledge` refuses another editor, a sub-agent when `main_thread_only`, or no approval of
  that digest.

## Acceptance

- Scenario `revise-needs-approval-of-change`: a revise with digest D and no approval of D: refused.
- Scenario `sub-agent-not-main-thread`: an item `main_thread_only`; a revise by a sub-agent of the
  editor session: refused; by its main thread with an approval of the digest: revised.
- Scenario `name-in-use` (with `story:block-remainders` M27): S1 Open named N; S2 opens named N:
  refused `NameInUse`; S1 ends; S2 opens: opened.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass.
