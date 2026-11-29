# R-04 decision: take B? With a found check, the Agents and Checks row stands above the timeline
Finding: UXF-013. Target metric: screen_only.actions and glance_cost.p95 of failing-check@1280x720.
A (now):    header, figures, timeline, then Agents and Checks side by side. Shot: shots/decision-a-failing-check.jpg, shots/decision-a-agent-lane.jpg (1440x900, where A and B measure the same); failing-check at 1280x720: shots/failing-check-1280x720-light-01.jpg.
B (change): on a session with a found check, the Agents and Checks row stands above the timeline; with nothing found the order stays A's; the embed page is not changed. Built behind the address parameter `?layout=b` (ui/app/src/router.ts `layoutB`, SessionPage.vue `blocks`). Shot: shots/decision-b-failing-check.jpg, shots/decision-b-agent-lane.jpg; agent-lane at 1280x720: shots/agent-lane+B-1280x720-light-01.jpg.

| step of the order | A | B | separates? |
|---|---|---|---|
| 1 hard gates (§ 4) | pass on failing-check and agent-lane (8 of 8 gating runs); A's two red scenarios of the first measure, back-to-list and embed-session, are outside B and green after the change set | pass: 8 of 8 gating runs complete and clean (report.md § Decision; gates.spec "on B" 8 of 8 in the gate); the keyboard gate does not run on B | no |
| 2 open S1, S2 findings (`found_on`, § 5) | 0, 1 (UXF-010, before the change set) | 0, 1: UXF-010 is the list's back link, which B does not change (its record says A only because no run of B goes back, T25) | no |
| 3 ratchet (§ 6) | failing-check@1280x720: actions 2, glance_cost.p95 2 | target better: 1 and 1. Worse beyond tolerance: agent-lane@1280x720 actions 2 to 3, looks 3 to 4, time_to_act_steps.max 1 to 2, glance_cost.p95 1 to 3, reading_load.max 142 to 192, median 141 to 185.5; failing-check@1280x720 reading_load.max 158 to 180, median 142 to 161. 1440x900 equal on every key | trade-off |
| 4 survey (§ 3.1) | no survey (no people) | no survey | no signal |
| 5 reviewers | both: B moves the scroll from failing-check to agent-lane and adds 22 to 50 words; the timeline's place depends on the session | both: B fixes the anchor failing-check at 1280x720 | no (both A) |

Reviewers:
- heuristic reviewer: A, Decision: A, B moves the one scroll at 1280x720 from failing-check (2 to 1 actions) to agent-lane (2 to 3, glance_cost.p95 1 to 3), ties on actions over the three viewports where they differ (13 to 13), and puts the timeline in a different place on a session without a found check (shots/review-planner-b-1440x900.png).
- report reviewer: A, Decision: A, B wins one scroll on failing-check@1280x720 where A already shows the check's name and "Found · 1 match" on the fold, but pushes agent-lane's whole timeline out of view (glance_cost.p95 1 to 3, actions 2 to 3) and adds 22 to 50 words beyond tolerance on both scenarios.
Trade-off: agent-lane@1280x720 screen_only.actions +1, screen_only.looks +1, screen_only.time_to_act_steps.max +1, glance_cost.p95 +2, reading_load.max +50, reading_load.median +44.5; failing-check@1280x720 reading_load.max +22, reading_load.median +19. Measured only: at 1024x768 agent-lane on B needs a scroll A does not (UXF-021).
Decision id: R-03-D1, to be written beside each of the values above if B lands; none is written now (B is not the default).
Recommendation: A, from step 5 (steps 1, 2 and 4 do not separate; step 3 is a trade-off; both reviewers, by their evidence, prefer A).
Default if unanswered by the next round: A, because B makes eight keys worse beyond tolerance.
Answer: open

B stays built behind `?layout=b` until the answer. It costs two scenarios' B runs in the gate and
16 runs in a round. If the answer is A, the next round removes B, the adapter's `decision` and
UXF-021, and UXF-013 goes back into triage with the other route R-03 named: spacing on the session
page cut down so that 52 px fit into 1280x720 without moving the timeline.
