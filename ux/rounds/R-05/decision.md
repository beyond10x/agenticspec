# R-05 decision: take B? The answers of three cards (a lane's cost, a check's status, the note "1 refused") print at 14 px
Finding: UXF-030. Target metric: none in the ratchet (L7 heuristic 15, key data at 14 px or more).
A (now):    the dashboard's type scale: tile labels 12.5 px, tile notes 12 px, a check's status 12.5 px, a lane's name 12.5 px and its model and cost 12 px. Shot: shots/review-refused-call-1280x720-light-01.jpg
B (change): these three answers at 14 px, above the labels around them (the lane's cost as a 14 px part of a 12 px line, the status pill and the tile note at 14 px). Shot: none, B is not built.

B is left out this round (the round brief: a layout choice with two reasonable versions goes here,
built behind a flag or left out). The order cannot be filled from measurements until B is built.

| step of the order | A | B | separates? |
|---|---|---|---|
| 1 hard gates (§ 4) | pass (task check:app, 79 of 79) | not built | no |
| 2 open S1, S2 findings (`found_on`, § 5) | 0, 0 | not built; UXF-030 is the only finding it touches, S3 | no |
| 3 ratchet (§ 6) | no key reads font size | not measured; reading load counts words, not size | tie (no key moves) |
| 4 survey (§ 3.1) | no survey (no people) | no survey | no signal |
| 5 reviewers | heuristic reviewer: 15 partial on A ("the truths of three cards are 12 to 12.5 px") | heuristic reviewer: its one-line fix is B | no measured B |

Reviewers:
- heuristic reviewer: no view, Decision: no view, A and B are partial on the same heuristics (1 and 3) and trade one scroll for one scroll, 19 screen-only actions each over failing-check and agent-lane at all viewports and 7 each at the gating ones. (That line answers R-03-D1, the only decision open when it reviewed.)
- report reviewer: A, Decision: A, the values are R-04's unchanged: B wins one scroll on failing-check@1280x720 and 1024x768, where A already shows "Found · 1 match" on the fold, but adds that scroll to agent-lane (glance_cost.p95 1 to 3, actions 2 to 3) and 22 to 50 words beyond tolerance, and both versions fail step 1 alike only on T27's line box. (Also R-03-D1.)
Trade-off: unknown until B is built. Expected cost: at 14 px "model-demo-large · $0.48" no longer fits the 176 px lane label column at 1280 px, so the lane's cost needs its own line or a shorter model name; the tile notes and status pills grow 2 px a line.
Decision id: R-05-D1, none written now (B is not the default and is not built).
Recommendation: A, from step 1 to 5 (a tie at every step recommends A).
Default if unanswered by the next round: A, because B is not built and the type scale is a design choice for the person; a later round builds B behind `?type=b` if the answer is "build B".
Answer: open

# R-03-D1 (UXF-013), carried

Not answered. R-04's default, A, stands. B stays built behind `?layout=b`, measured beside A in
this round (report.md § Decision) and played by keyboard for the first time (keyboard.spec.ts, 2 of
2 on B). The values are R-04's unchanged; both reviewers' lines above are about R-03-D1.
