# S-03 triage

Inputs: `report.md`, `review-heuristics.md` (4 pass, 8 partial, 1 fail, 3 not observed),
`review-report.md` (fit to send; every headline number reproduces, reading load cannot be
recomputed from a record, T2).

## Caveats

- The headline numbers in `report.md` and the `trend.md` row measured before the change set are
  the same as S-02 except the sums, which the baseline had already taken: actions 64, looks 76,
  reading load max 5596 (M3 of the report review).
- The round used 13.0 of its 14 min Playwright bound (T1). The new task adds about 40 s.
- The sweep grew from 45 to 75 pages (T6); SUF-007's counts are stale (M4: 54 pages at 1024x768,
  70 of 75 at 390x844).
- The measure files did not come back from the build node (T2); `round.json` keeps no word
  counts per look.
- No recordings and no survey: confidence 2 means a metric or the report review and the
  heuristic review agree.

## Did the last change sets move their metrics?

| change set (S-02) | target metric | S-02 | S-03 before | moved? |
|---|---|---|---|---|
| SUF-001 frames | page-sweep frame checks | 0 problems | 0 problems | held |
| SUF-002 search result first | best-variant actions 1440/1280 | 4 / 4 | 4 / 4 | held |
| SUF-005 contents before links | key presses to harness KPIs | under 30 | under 30 (findings test green) | held |
| SUF-008 scroll boxes focusable | axe scrollable-region-focusable at 390 | 0 | 0 | held |
| SUF-013 key data 14 px | font-size check | green | green | held |

## Priority

`priority = severity weight x frequency x confidence / cost`; frequency = task runs affected over
the 70 task runs of S-03 (7 tasks x 5 viewports x 2 themes), or tasks over 7 where the defect is on
a page every run passes.

| finding | sev | freq | conf | cost | priority |
|---|---|---|---|---|---|
| SUF-015 type names break mid-word | S2 | 40/70 | 2 (heuristic, report M5) | S | 3.43 |
| SUF-016 three block counts on /docs/blocks | S3 | 5/7 | 1 | S | 0.71 |
| SUF-003 layer map taller than a screen | S3 | 5/7 | 1 | M | 0.36 |
| SUF-011 drawer title cut off at 768 | S3 | 12/70 | 2 (contract, heuristic) | S | 0.34 |
| SUF-017 end states only a border | S3 | 2/7 | 1 | S | 0.29 |
| SUF-018 type row not marked | S3 | 1/8 (new task) | 1 | S | 0.13 |
| SUF-006 KPI table sideways below 1440 | S3 | 6/70 | 2 | M | 0.09 |
| SUF-007 tables sideways at 1024 and 390 | S3 | 10/70 | 2 | M | 0.07 |
| SUF-010 drawer panel wider than drawer | S3 | 2/70 | 1 | S | 0.03 |
| SUF-019 ladder page scrolls sideways | S3 | 0 runs, 1/75 pages | 1 | S | 0.01 |
| SUF-020 3 pages box-scroll at gating widths | S3 | 0 runs, 3/75 pages | 1 | M | 0.02 |
| SUF-004, 009, 012, 014 | S3 | | 1 | S-M | below 0.05 |

No S1 finding.

## Change set (5)

1. SUF-015 (S2), in part: a linked type name keeps its width in a table cell. Target: the SUF-015
   tests; `reading_load` and actions of the block-page tasks no worse. The rest (command, error
   and builtin names in columns without a link) stays open: `overflow-wrap: break-word` for every
   name fails the layout gate at 1280x800; next is a break opportunity written by the generator.
2. SUF-016: the lede of /docs/blocks counts the blocks from the specification (21 became 24).
   Target: the SUF-016 test.
3. SUF-011, with SUF-010 (one CSS rule set, one place, the same 768x1024 runs): the drawer's
   panels take the drawer's width, and its title drops the "/ beyond10x" suffix. Target: the
   measured pass of the 768x1024 runs that start on / or /docs (12 of 14 had one problem, this
   one); the best-variant run at 768x1024 that stopped in the menu.
4. SUF-017: "Ends in ..." under each lifecycle. Target: the SUF-017 test; toolcall and trigger
   reading load within tolerance.
5. SUF-018: the row a type link leads to is marked, on its page and from another block's page.
   Target: the SUF-018 test; the new task price-type-of-model completes at every gating
   viewport. By the formula it ranks below SUF-003; taken in because type navigation is the task
   this round adds.

SUF-003 needs a layout decision (`decision.md`); B is not built this round.

## Tool fixes beside the change set

None this round. T1 (round time) is the first change of S-04: cut the sweep's cost (axe at the
measured viewports once per page, not per theme, or the sweep in its own project), not the bound.

## Measured after the change set

`report-after.md` and `round-after.json`; the trend row of S-03 is this run. Before is `report.md`.

| column | before | after | after, the 7 tasks of before |
|---|---|---|---|
| gating pass | 28/28 | 32/32 | 28/28 |
| measured pass | 2/42 | 18/48 | 14/42 |
| distinct problems | 13 | 12 | 12 |
| axe rules (sweep) | 0 | 0 | 0 |
| actions (sum) | 64 | 80 | 63 |
| looks (sum) | 76 | 94 | 75 |
| reading load max (sum) | 5596 | 6493 | 5596 |
| open S1/S2/S3 | 0/0/9 | 0/1/9 | |

- Change 3 (drawer) moved its target: all 14 runs at 768x1024 except gate-kpis-of-authority (SUF-006) are clean, and best-variant-of-author-reviewer completes there.
- Change 1 and 4: trigger-block-lifecycle at 1440x900 needs one scroll fewer (actions 6 to 5); its reading_load.median rose 209 to 224.5, a trade-off kept with a decision note in baseline.json, open for the owner.
- price-type-of-model is new: 8 actions at the gating viewports, complete and clean at every viewport but 390x844 (3 box scrolls, SUF-007).
- The open S2 is SUF-015, filed in this round and fixed in part.
