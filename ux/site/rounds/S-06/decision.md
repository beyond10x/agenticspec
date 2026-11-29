# S-06 decision: take B? Below 997 px a row of a Markdown table drawn as one block, each cell under the name of its column
Finding: SUF-026 (and the phone part of SUF-007). Target metric: measured pass at 390x844 (the runs that fail on a table of a block or architecture page), and the layout contract "scrolls sideways in its box: div.b10x-table-wrap" of the page sweep at 390x844 (not ratcheted: measured viewport).
A (now):    a table keeps its columns at every width and scrolls sideways in its box (b10x-table-wrap) when it is wider. Shot: shots/decision-a.png
B (change): below 997 px, a row is one block and each cell sits under the name of its column; the header row is read out only. Built behind a flag the reader's browser holds (`?tables=rows` sets it, `?tables=` drops it; docusaurus.config.ts, website/src/rehype/cellLabels.ts, blocks.css). Shot: shots/decision-b.png

| step of the order | A | B | separates? |
|---|---|---|---|
| 1 hard gates (§ 4) | pass (S-06 gate) | the B test passes with the flag (no table of the harness, trigger and model pages scrolls sideways at 390x844); not measured by a round | no |
| 2 open S1, S2 findings (`found_on`, § 5) | 0, 0 | not measured | no |
| 3 ratchet (§ 6) | not ratcheted (measured viewport); 12 of the 16 summed runs at 390x844 fail on a table box (S-06 before) | not measured; the gating viewports are above 997 px, where B draws nothing new | no |
| 4 survey (§ 3.1) | no survey on this site | no survey | no |
| 5 reviewers | no view (S-06 reviews judged A only) | no view | no |

Reviewers:
- heuristic reviewer: no view, Decision: no view, the round dir holds no measured A and B pair.
- report reviewer: no view, Decision: no view, because the round dir holds no measured A and B (SUF-009's B was never built), so there is nothing to choose between.
Trade-off: none known at the gating viewports; on a phone a table of n columns takes about n times the height.
Decision id: none (B makes no key worse; nothing measured).
Recommendation: A, from step 1 (a tie at every step recommends A until S-07 measures B with the flag on).
Default if unanswered by the next round: A, because B is not measured yet; S-07 measures both (the round command with the flag set in the browser).
Answer: open, 2026-11-29

Why this decision: by the formula SUF-026 (0.18, on the anchor card find-harness-kpis) is the largest hill left at 390x844 now that the layer map is decided (SUF-009 answered A). SUF-031 (0.18) also needs a decision, since showing the link of the open page in the sidebar makes a reading-load key worse; it waits for S-07, at most one decision per round.
