# S-05 triage

Inputs: `report.md` (before), `review-heuristics.md` (5 pass, 9 partial, 1 fail, 1 not observed;
filed SUF-027, SUF-028), `review-report.md` (fit to send; every headline number reproduces from
`raw/`; M1, M2, T1 to T14).

## Caveats

- New this round: a rotating card, `deployment-ends-from-ladder` (adapter `rotating`). It starts on
  the ladder page and ends at the Deployment lifecycle, the two pages SUF-019 and SUF-020 name and
  no fixed card passed, so the formula sees them. It is gated and measured, and left out of the
  trend's counts and sums and of the ratchet; the trend gives it a column.
- For the 8 summed tasks the before-measure equals S-04 after (report review § 1): the site had not
  changed. The first before-run was measured again once the report copied the run files into
  `raw/` (the build node does not return `target/site-ux/measure`); its numbers were the same.
- No recordings and no survey: confidence 2 means two of the run files, the sweep, the report
  review and the heuristic review agree.
- The measure time is not comparable between runs: the sweep reads axe-core results from the cache
  of the built HTML (T12). Before 264 s with the cache warm, after 444 s on a new build.

## Did the last change sets move their metrics?

| change set (S-04) | target metric | S-04 after | S-05 before | moved? |
|---|---|---|---|---|
| SUF-015 names break between words | the SUF-015 tests | green | green | held |
| SUF-024 map card counts wrap | the SUF-024 test | green | green | held |
| SUF-023 status chips in the cells' words | the SUF-023 test | green | green | held |
| SUF-007 1024 px part | measured pass at 1024x768; sweep pages at 1024x768 | 14 of 16; 4 | 14 of 16; 4 | held |
| SUF-004 chip names | the SUF-004 test; gate-kpis-of-authority completes at the gating viewports | green; 4 of 4 | green; 4 of 4 | held |

## Priority

`priority = severity weight x frequency x confidence / cost`; frequency = task runs affected over
the 90 task runs of S-05 (9 cards x 5 viewports x 2 themes), from `raw/`.

| finding | sev | freq | conf | cost | priority |
|---|---|---|---|---|---|
| SUF-020 deployment lifecycle; lifecycles on a phone | S3 | 18/90 (rotating card 10; harness, trigger, what-question, find-harness at 390) | 2 (runs, both reviews) | M | 0.20 |
| SUF-009 layer map on a phone | S3 | 14/90 | 2 (runs, sweep) | M | 0.16 (decision) |
| SUF-019 ladder page sideways | S3 | 6/90 (rotating card, measured) | 2 (runs, report review M2) | S | 0.13 |
| SUF-026 table code breaks inside words below 997 px | S3 | 22/90 | 1 | M | 0.12 (design choice, waits) |
| SUF-022 filters only a tint, chip counts ignore the other filters | S3 | 10/90 | 1 | S | 0.11 |
| SUF-025 result count 13.1 px muted | S3 | 10/90 | 1 | S | 0.11 |
| SUF-028 sidebar "Deployment" opens the guide (the review's one fail) | S3 | 10/90 | 1 | S | 0.11 |
| SUF-021 UNMAPPED and gap ids on block pages | S3 | 10/90 | 1 | S | 0.11 |
| SUF-029 ladder's link to the blocks 2,270 px down (new, report review M1) | S3 | 10/90 | 1 | S | 0.11 |
| SUF-007 tables sideways on a phone | S3 | 16/90 | 2 | L | 0.09 |
| SUF-006 KPI table at 1024 and below | S3 | 6/90 | 2 | M | 0.07 |
| SUF-027 lifecycle labels collide (new) | S3 | 10/90 | 1 | M | 0.06 |
| SUF-003, SUF-012, SUF-014 | S3 | as S-04 | 1 | | below 0.05 |

No S1 finding. Five tie at 0.11 and none is on an anchor card. SUF-022 and SUF-025 are taken
because they sit on a fixed card (gate-kpis-of-authority, every run) and share one component;
SUF-028 because it is the heuristic review's one fail (heuristic 13). SUF-021 (a change of the
docs generator and every block page) and SUF-029 are next.

## Change set (5)

1. SUF-020, the deployment part: a lifecycle wider than its column is drawn top to bottom, one
   state per row, arcs on its sides, chosen by a container query of the figure
   (`website/src/components/blocks/Lifecycle.tsx`). Target: the two SUF-020 deployment tests; the
   rotating card's gating runs; sweep pages with a layout problem at the gating viewports (2).
   With it, T13: the lifecycle check of a card reads the end states drawn on the screen.
2. SUF-019: the ladder tables in the scroll box of the Markdown tables, cells that wrap below
   1200 px, file names that break after a hyphen. Target: the SUF-019 test; the rotating card at
   1024x768 and 768x1024.
3. SUF-022: "Filters: authority, gate" with a Clear control beside the count; chip counts over the
   rows the other filters leave. Target: the SUF-022 test; gate-kpis-of-authority reading load in
   tolerance.
4. SUF-025: the result count at 14 px in the body colour. Target: the SUF-025 test.
5. SUF-028: the sidebar entry reads "Deploying an architecture"; the guide links the Deployment
   lifecycle from its first paragraph. Target: the SUF-028 test.

SUF-009 enters as this round's decision (`decision.md`): B not built, default A. SUF-026 is the
other design choice and waits for a round with no decision open; SUF-003 keeps its default A.
Out by the formula, regression assets written and marked open: SUF-006 (red), SUF-020's catalog
table (red, in `e2e/debt.ts`).

## Tool fixes beside the change set

- The rotating card in the adapter, the report, the trend and the ratchet (`SUMMED`).
- T2 (raw files not returned from the build node): closed, the report copies every run file into
  `raw/` (90 runs, 150 sweep files, 1.2 MB).
- `round.sh S-nn after` writes report-after.md, round-after.json, raw-after/ and shots-after/
  and the trend row; S-04 renamed the files by hand.
- T11: the problem list counts runs, each named by card, viewport and theme.
- T13: see change 1. T14: the rotating card is marked in the worst moments and the metrics table.
- The keyboard gate steps with the arrow keys once its target is on the screen: a Page Down step
  passed over the taller Deployment lifecycle.
- Not done: T3 (axe-core cached per path), T6 (sweep compared with the last round only by count),
  T7 (worst-moment shot), T10 (problemKey merges boxes of a class), T12 (cache hits not reported).

## Measured after the change set

`report-after.md`, `round-after.json`, `raw-after/`; the trend row of S-05 is this run.

| column | before | after |
|---|---|---|
| gating pass (summed) | 32/32 | 32/32 |
| measured pass (summed) | 28/48 | 28/48 |
| distinct problems (summed) | 12 | 9 |
| axe rules (sweep) | 0 | 0 |
| actions / looks (sum) | 80 / 94 | 80 / 94 |
| reading load max (sum) | 6500 | 6540 (+2 in every summed run from SUF-028's sidebar label, +4 more in gate-kpis-of-authority from SUF-022's line; every value in tolerance) |
| open S1/S2/S3 | 0/0/12 | 0/0/11 (closed SUF-019, 022, 025, 028; filed SUF-027, 028, 029) |
| rotating pass, gating / measured | 0/4, 0/6 | 4/4, 4/6 |
| sweep pages with a layout problem, 1440 / 1280 / 1024 / 768 / 390 | 2 / 2 / 4 / 4 / 69 | 1 / 1 / 2 / 2 / 69 |
| measure wall time (bound 600 s) | 264 s (axe cache warm) | 444 s |

- Change 1 moved its target: no box of the deployment page scrolls sideways at the gating
  viewports, the rotating card passes all 4 gating runs, and the gating sweep keeps one page, the
  catalog (SUF-020, open). The rotating card takes one more scroll at 1440x900 (8 to 9 actions): the lifecycle drawn top to bottom is taller (not ratcheted).
- Change 2 moved its target: the ladder page left the sweep at 1024x768 and 768x1024, and the
  rotating card passes there. At 390x844 it still fails (layer map SUF-009, tables SUF-007).
- The summed measured pass did not move: its 20 failing runs are the phone (16, SUF-007, SUF-009)
  and gate-kpis-of-authority at 1024 and 768 (4, SUF-006), none in this set.
