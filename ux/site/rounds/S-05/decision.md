# S-05 decision: take B? Below 600 px the layer map as a list by layer, not a 780 px map that scrolls in its box
Finding: SUF-009. Target metric: measured pass at 390x844 (the runs through /docs/blocks), and screen_only.actions of the tasks that pass the map on a phone (not ratcheted: measured viewport).
A (now):    the layer map is one 780 px SVG at every width; on a phone it scrolls sideways in its box. Shot: shots/layer-of-workspace-390x844-dark-04.jpg
B (change): below 600 px the map is drawn as a list of its layers, each with its block cards stacked under the layer's name. Shot: none (B is not built).

| step of the order | A | B | separates? |
|---|---|---|---|
| 1 hard gates (§ 4) | pass | not built | no |
| 2 open S1, S2 findings (`found_on`, § 5) | 0, 0 | not built | no |
| 3 ratchet (§ 6) | not ratcheted (measured viewport); 14 of 90 runs show the map frame scrolling, layer-of-workspace stops at 390x844 | not built | no |
| 4 survey (§ 3.1) | no survey on this site | no survey | no |
| 5 reviewers | heuristic 3 partial (SUF-009 cited) | no view | no |

Reviewers:
- heuristic reviewer: no view, Decision: no view, the round holds no measured A and B to judge between.
- report reviewer: no view, Decision: no view, the round dir holds no A and B measurements and no decision is open, so no step of the order has anything to separate.
Trade-off: none known; B is not built.
Decision id: none (B makes no key worse; nothing measured).
Recommendation: A, from step 1 (a tie at every step recommends A).
Default if unanswered by the next round: A, because B is not built or measured; it is built behind a flag in the round that takes it.
Answer: A, 2026-11-29, the owner (recorded in S-06: the frame is accepted by the contract through the adapter's scroll_boxes; SUF-009 closed by decision)

Why this and not another: by the formula SUF-009 (0.16) ranks second after SUF-020 and its fix is a layout choice with two reasonable versions (a list by layer, or the map in two columns as SUF-003's B). SUF-026 (0.12, a field table as one block per row below 997 px) is the other design choice of this round and waits, at most one decision per round. SUF-003 keeps its default A.
