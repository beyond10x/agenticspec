# S-04 decision: take B? The layer map shows every block card in its first screen at 1440x900
Finding: SUF-003. Target metric: screen_only.actions of find-harness-kpis, toolcall-lifecycle,
what-question-depends-on and price-type-of-model (the scrolls on the map).
A (now):    the map draws one row per layer, 10 at the top, and is taller than a screen; the
            cards of layers 0 to 6 are below the fold. Shot: shots/layer-of-workspace-1440x900-light-03.jpg
B (change): the map draws layers side by side in two columns (or cards half as tall), so all 24
            cards are in the first screen at 1440x900. Not built in S-03 or S-04. Shot: none

| step of the order | A | B | separates? |
|---|---|---|---|
| 1 hard gates (§ 4) | pass | not built | no |
| 2 open S1, S2 findings (`found_on`, § 5) | 0, 1 (SUF-015) before the change set | not built | no |
| 3 ratchet (§ 6) | find-harness-kpis 6 actions at 1440x900 | not measured | no |
| 4 survey (§ 3.1) | no survey | no survey | no |
| 5 reviewers | no view | no view | no |

Reviewers:
- heuristic reviewer: no view, Decision: no view, the round holds no B of the layer map to judge against A.
- report reviewer: no view, Decision: no view, B (the layer map in two columns) was not built or measured in S-04, so no step of the order can separate A and B.
Trade-off: not known until B is measured; a map in two columns is narrower per layer and may
scroll sideways below 1440 px (SUF-009 at 390x844).
Decision id: none (B makes no key worse; B is not built).
Recommendation: A, from a tie at every step.
Default if unanswered by the next round: A, because B is not built and nothing measures it yet.
Why B is not built in S-04: the card positions of the map are computed by the docs generator
(`crates/agenticspec-docs/src/layout.rs` into `website/src/generated/blocks.json`); B needs a
second layout there and in BlockMap.tsx, behind a flag, which does not fit beside the five changes
the formula chose (SUF-003 ranks fifth, 0.31, and a decision blocks no other change).
Answer: A, 2026-11-29, the default (the owner did not answer between S-03 and S-04). D1 taken on default.
