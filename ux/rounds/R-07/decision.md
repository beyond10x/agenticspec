# R-07 decisions

## R-03-D1 and R-05-D1: answered A

Both were answered A by the owner on 2026-11-29. R-03-D1: B, the Agents and Checks row above the
timeline behind `?layout=b`, is removed from the app (`ui/app/src/router.ts`,
`ui/app/src/pages/SessionPage.vue`), from the adapter and from the gates; nothing else used it.
UXF-013 and UXF-021 are closed as decided A, R-03-D1. R-05-D1: B was never built; UXF-030 is
closed as decided A, R-05-D1. No baseline value carries either id.

# R-07-D1: take B? With an agent chosen, the cards that count the whole session say so
Finding: UXF-036. Target metric: none in the ratchet (L7 heuristics 2 and 12).
A (now):    with an agent chosen, the tiles, Checks, Cost by model and Prompts by author count the
            whole session and say nothing about it. Shot: shots/agent-lane-1440x900-light-03.jpg
B (change): not built. Two ways are reasonable: a "whole session" note on those cards (more words
            on every agent-lane and sub-agent-tools look, where reading load has little headroom),
            or cards that follow the chosen agent (new per-agent figures, an M).

| step of the order | A | B | separates? |
|---|---|---|---|
| 1 hard gates (§ 4) | pass (task check:app) | not built | no |
| 2 open S1, S2 findings (`found_on`, § 5) | 0, 0 | not built | no |
| 3 ratchet (§ 6) | no target key | not built | no |
| 4 survey (§ 3.1) | no survey (no people) | no survey | no signal |
| 5 reviewers | no view this round (filed after both reviews) | no view | no |

Reviewers:
- heuristic reviewer: no view, Decision: no decision this round.
- report reviewer: no view, Decision: no decision this round.
Trade-off: none measured.
Decision id: R-07-D1, written beside no baseline value.
Recommendation: A (a tie at every step recommends A).
Default if unanswered by the next round: A; on "build B", R-08 builds the chosen B behind `?scope=b` and measures it on agent-lane and sub-agent-tools.
Answer: open
