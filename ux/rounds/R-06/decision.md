# R-06 decisions: both carried, default A for both

No new decision this round. The two open ones are unanswered, so their defaults stand: A for both.

# R-03-D1 (carried): take B? With a found check, the Agents and Checks row stands above the timeline
Finding: UXF-013. Target metric: `screen_only.actions` and `glance_cost.p95` of failing-check@1280x720.
A (now):    the timeline first, then the Agents and Checks row. Shot: shots/decision-a-failing-check-1280x720.jpg
B (change): behind `?layout=b`, the row first when a check found something. Shot: shots/decision-b-agent-lane-1280x720.jpg

| step of the order | A | B | separates? |
|---|---|---|---|
| 1 hard gates (§ 4) | pass (task check:app, 96 of 96) | pass (the gates and the keyboard gate on B) | no |
| 2 open S1, S2 findings (`found_on`, § 5) | 0, 1 before the change set (UXF-033, both); 0, 0 after | the same | no |
| 3 ratchet (§ 6) | failing-check@1280x720 actions 2, p95 2 | target better (actions 1, p95 1); worse beyond tolerance on agent-lane@1280x720 (actions 2 to 3, looks 3 to 4, time to act 1 to 2, p95 1 to 3, reading load max 142 to 192) and failing-check@1280x720 reading load (158 to 180) | trade-off |
| 4 survey (§ 3.1) | no survey (no people) | no survey | no signal |
| 5 reviewers | report reviewer: A | heuristic reviewer: no view | A by evidence |

Reviewers:
- heuristic reviewer: no view, Decision: no view, A and B are partial on the same heuristics (1 and 3) and trade a scroll on failing-check for a scroll on agent-lane, 7 screen-only actions each at the gating viewports and 18 against 19 over all five.
- report reviewer: A, Decision: A, B wins one scroll on failing-check at 1280x720 and 1024x768, where A already shows "Found · 1 match" on the fold, but adds a scroll to agent-lane at 1280x720, 1024x768 and now 390x844 (actions 2 to 3, glance_cost.p95 1 to 3) and 22 to 50 words beyond tolerance, with both versions equal on gates and open S1/S2.
Trade-off: agent-lane@1280x720 actions, looks, time to act, glance_cost.p95, reading load; failing-check@1280x720 reading load.
Decision id: R-03-D1, written beside no baseline value (A stays).
Recommendation: A, from step 5 (steps 1 to 4 do not separate; step 3 is a trade-off).
Default if unanswered by the next round: A, because B makes keys worse.
Answer: open; A by default (R-04 to R-06)

# R-05-D1 (carried): take B? The answers of three cards print at 14 px
Finding: UXF-030. Target metric: none in the ratchet (L7 heuristic 15).
A (now):    the dashboard's type scale (12 to 12.5 px for the answers). B (change): not built.

The heuristic reviewer saw UXF-030 on a fourth card this round (quiet-session's "Passed" at 12.5 px).
B is not built, so steps 1 to 5 cannot be filled from measurements; both reviewers: no decision.

Recommendation: A (a tie at every step recommends A).
Default if unanswered by the next round: A; a later round builds B behind `?type=b` if the answer is "build B".
Answer: open; A by default (R-05, R-06)
