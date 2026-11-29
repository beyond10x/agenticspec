# R-03 decision: take B? With a found check, the Agents and Checks row stands above the timeline
Finding: UXF-013. Target metric: screen_only.actions and glance_cost.p95 of failing-check@1280x720 (2 and 2; 1 and 1 at 1440x900).
A (now):    header, figures, timeline, then Agents and Checks side by side. At 1280x720 the found check sits on the bottom edge and costs one scroll (`scroll 51.65625`). Shot: shots/failing-check-1440x900-light-02.jpg; target/ux/measure/shots/failing-check-1280x720-light-01.jpg of R-03.
B (change): when a check found something, the Agents and Checks row moves above the timeline; with nothing found the order stays A's. Shot: none, B is not built in R-03.

| step of the order | A | B | separates? |
|---|---|---|---|
| 1 hard gates (§ 4) | pass (R-03: 20 of 20 gating runs clean) | not built | no |
| 2 open S1, S2 findings (`found_on`, § 5) | 0, 1 (UXF-010) | not measured | no |
| 3 ratchet (§ 6) | failing-check@1280x720: actions 2, glance_cost.p95 2 | not measured; expected 1 and 1 there, and agent-lane loses the timeline from the first screen at 1280x720 (its lane button would need a scroll) | no |
| 4 survey (§ 3.1) | no survey (no people) | no survey | no |
| 5 reviewers | heuristic reviewer: heuristic 16 partial, the checks below the fold at 1280x720 | not reviewed | no |

Reviewers:
- heuristic reviewer: no view, Decision: no view, no design decision is open in R-03 and the round measured one version only.
- report reviewer: no view, Decision: no view, no design decision is open in R-03 and the round measured one version only.
Trade-off: B would move the timeline, the target of agent-lane, one screen down at 1280x720 on a session with a found check; the fixtures' only session with a found check is the one agent-lane opens. Not measured.
Decision id: R-03-D1, to be written beside every baseline value B makes worse; none yet.
Recommendation: A, from step 1 (a tie at every step, B is not built).
Default if unanswered by the next round: A, because B is unmeasured and would trade agent-lane's first screen for failing-check's.
Answer: open

Why a decision and not a change: two reasonable layouts serve two anchor-like tasks on the same
page (what went wrong: Checks; who did what: the timeline). Spacing cut down to fit 52 px into
1280x720 is the other route; it is also a layout choice, and the round leaves both to the answer.
To compare in R-04, B is built behind a flag (an address parameter) and the round measures both.
