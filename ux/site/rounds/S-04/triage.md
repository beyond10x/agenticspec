# S-04 triage

Inputs: `report.md` (before), `review-heuristics.md` (5 pass, 9 partial, 0 fail, 2 not observed;
filed SUF-021 to SUF-025), `review-report.md` (fit to send; every headline number reproduces; M1 to
M3, T1 to T10).

## Caveats

- `report.md` and `round.json` measure the tree of 7e9c076, S-03's change set after its merge: the
  same numbers as S-03 after (report review § 1). Its `+dirty` (T9) is this round's doing: a
  `slot` job of the session synced the tree to the build node while the round ran, so the report
  worker saw changed files. Some sweep tests of that run may have loaded the cheaper sweep of
  change T1 for the same reason; the task runs did not.
- The round took 12.2 min of Playwright's 14 (T1). Measured after the change set: see the last
  section.
- No recordings and no survey: confidence 2 means two of the metric, the report review and the
  heuristic review agree.
- SUF-007's counts in its record were stale (M3); the S-04 sweep: 54 pages at 1024x768, 70 of 75
  at 390x844.
- M1 of the report review (new boxes that scroll on six block pages) is SUF-007; M2 (14 to 19
  actions on a phone against 5 to 9) is the map and the long pages on a phone, SUF-003 and SUF-009;
  no new record for either.

## Did the last change sets move their metrics?

| change set (S-03) | target metric | S-03 after | S-04 before | moved? |
|---|---|---|---|---|
| SUF-015 linked type names | the SUF-015 test of linked names | green | green | held |
| SUF-016 one block count | the SUF-016 test | green | green | held |
| SUF-011 with SUF-010 drawer | measured pass at 768x1024 | 12 of 14 runs | 12 of 14 runs | held |
| SUF-017 end states in words | the SUF-017 test; toolcall, trigger reading load | green; in tolerance | green; in tolerance | held |
| SUF-018 type row marked | the SUF-018 test; price-type-of-model at the gating viewports | green; 4 of 4 | green; 4 of 4 | held |

## Priority

`priority = severity weight x frequency x confidence / cost`; frequency = task runs affected over
the 80 task runs of S-04 (8 tasks x 5 viewports x 2 themes), or pages over the 75 swept pages for a
defect no task run passes.

| finding | sev | freq | conf | cost | priority |
|---|---|---|---|---|---|
| SUF-015 names break mid-word (rest) | S2 | 50/80 | 2 (S-03 heuristic, test) | S | 3.75 |
| SUF-024 map card cuts "41 KP" | S3 | 60/80 (6 tasks pass the map) | 1 | S | 0.75 |
| SUF-023 two status vocabularies | S3 | 30/80 | 1 | S | 0.38 |
| SUF-007 tables sideways at 1024 and 390 | S3 | 26/80 | 2 (contract, M3) | M | 0.33 |
| SUF-003 layer map taller than a screen | S3 | 50/80 | 1 | M | 0.31 (decision) |
| SUF-004 chip names fuse label and count | S3 | 10/80 | 1 | S | 0.13 |
| SUF-021 UNMAPPED and gap ids on block pages | S3 | 10/80 | 1 | S | 0.13 |
| SUF-022 active filter only a tint | S3 | 10/80 | 1 | S | 0.13 |
| SUF-025 result count 13.1 px | S3 | 10/80 | 1 | S | 0.13 |
| SUF-009 layer map 780 px on a phone | S3 | 10/80 | 2 | M | 0.13 |
| SUF-006 KPI table sideways below 1440 | S3 | 6/80 | 2 | M | 0.08 |
| SUF-020 boxes sideways at gating widths | S3 | 0 runs, 3/75 pages | 2 (sweep, M1 of S-03) | M | 0.04 |
| SUF-019 ladder page scrolls sideways | S3 | 0 runs, 1/75 pages | 1 | S | 0.01 |
| SUF-012, SUF-014 | S3 | as S-03 | 1 | S | below 0.05 |

No S1 finding. Ties at 0.13: SUF-004 is taken, because its regression asset was already written
(S-01) and the card of gate-kpis-of-authority clicks the chip by its name in every run.

## Change set (5)

1. SUF-015 (S2), the rest: a rehype plugin (`website/src/rehype/codeBreaks.ts`) writes break
   points between the words of a name in a table cell, and from 997 px the cells drop
   `overflow-wrap: anywhere`. Target: the SUF-015 test of words (76 broken words before); actions and reading load
   of the block-page tasks no worse. Side effect taken into SUF-020: the rule table of /docs/scenarios
   fits the gating widths (920 px before). The ports tables of architecture pages keep the old rule
   (SUF-026, filed).
2. SUF-024: the count row of a map card wraps. Target: the SUF-024 test (8 cards past their edge).
3. SUF-023: the Status chips read the words of the status cells. Target: the SUF-023 test;
   gate-kpis-of-authority reading load inside tolerance.
4. SUF-007, the 1024 px part: from 997 to 1199 px the contents column gives way to the collapsible
   "On this page", so the article is about 690 px, not 511. Target: the SUF-007 test (harness at
   1024x768); measured pass at 1024x768; pages with a box that scrolls sideways at 1024x768 (54).
5. SUF-004: chip names "gate 53 KPIs". Target: the SUF-004 test; gate-kpis-of-authority completes.

SUF-003 enters as a decision (`decision.md`): unanswered, D1 taken on default A; B is not built.
Out by the formula, with their regression assets written and marked open: SUF-019 (red), SUF-020
(deployment and catalog, red), SUF-006 (red). The brief listed SUF-019, SUF-020 and the 1024 hill
in that order; the formula puts the three findings the heuristic review filed (SUF-024, SUF-023)
and SUF-007 ahead of SUF-019 and SUF-020, which no task run passes.

## Tool fixes beside the change set

- T1 (round time), first: the page sweep runs every axe-core rule once per page and theme, at the
  first gating viewport, and only the rules that depend on the width (`LAYOUT_RULES`:
  scrollable-region-focusable, target-size) at the other four viewports in the light theme; the
  dark sweep does not resize. A probe on five pages: a full scan 0.8 to 4.2 s, the width rules 0.3
  to 0.9 s. A full scan already on disk answers the width rules. Every record keeps its start and
  end; `report.spec.ts` writes the time into report.md and round.json and fails the round, after
  writing it, when the measure step's wall time is over `MEASURE_BOUND_S` = 600 s (4 min under
  Playwright's 14). Colours at narrow widths are scanned by the task runs only, which run every
  rule at every viewport and theme for the pages they visit.
- T2 in part: each look of the bot logs its words, so reading load can be recomputed from
  round.json `runs[].log`.
- T4: the bot stops when a scroll would undo the last one, and says when a box clips the target
  sideways.
- T5: the page gate applies the whole layout contract at the gating viewports; the two open pages
  of SUF-020 are debt in `e2e/debt.ts`.
- T6 in part: the report's gate section names the sweep's pages with a layout problem at the
  gating viewports and the page count against the last round.
- T8: the report compares with the last round's after-measurement when it has one.
- T3 in part: the Levels line says what axe-core runs where, not "every moment".
- New, found in the build: reading load counted text for screen readers only (a 1 px box); the
  bot now skips it (gate-kpis-of-authority would have read 9 more words after SUF-004).
- Not done: T7 (worst-moment shot), T10 (problemKey merges a second box of a class), T2's raw
  files from the build node.

## Measured after the change set

`report-after.md` and `round-after.json`; the trend row of S-04 is this run. Before is `report.md`
(the shots in `shots/` are the before run's; the after run's are not kept).

| column | before | after |
|---|---|---|
| gating pass | 32/32 | 32/32 |
| measured pass | 18/48 | 28/48 (1024x768: 4 to 14 of 16) |
| distinct problems | 12 | 12 (the same keys: a key drops the box sizes, T10) |
| axe rules (sweep) | 0 | 0 |
| actions (sum) | 80 | 80 |
| looks (sum) | 94 | 94 |
| reading load max (sum) | 6493 | 6500 (gate-kpis +2/+3 from SUF-023's words, best-variant +1; in tolerance) |
| open S1/S2/S3 | 0/1/9 | 0/0/12 |
| sweep pages with a layout problem, 1440 / 1280 / 1024 / 768 / 390 | 3 / 3 / 54 / 5 / 70 | 2 / 2 / 4 / 4 / 69 |
| time: Playwright / measure wall / sweep summed / tasks summed | 12.2 min / not recorded / 1710 s / 1184 s | 6.5 min / 385 s (bound 600) / 513 s / 1015 s |

- T1: the round takes 6.5 of its 14 min. The bound was run red once: with `MEASURE_BOUND_S` set to
  60 the report project wrote the report and failed, "the measure step took 385 s, over its bound
  of 60 s"; the bound is back at 600.
- Change 4 moved its target: 54 pages at 1024x768 had a box that scrolls sideways, now 4; 10 more
  measured runs pass at 1024x768.
- Change 1: the scenarios page left the gating-width sweep (3 to 2 pages). A first after-run
  without the rule below 997 px stopped price-type-of-model at 390x844 (its Types row clipped
  sideways); the rule went back for widths below 997 px (SUF-026), and the second run, this one,
  completes it again.
- The open S2 count went from 1 to 0 (SUF-015 closed); open S3 rose from 9 to 12: five filed by the
  heuristic review and SUF-026, three closed (SUF-004, SUF-023, SUF-024).
