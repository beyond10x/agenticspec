# S-05 review: report reviewer

Verdict: **fit to send**, with the caveats of § 4. Every headline number and all 90 per-run rows
reproduce from `raw/`. Default action: send. In triage:
- refresh SUF-019, SUF-020 and SUF-007 (M2);
- decide on M1 (the ladder's link to the building blocks);
- keep T7, T10, T11 and T13 open as tool stories.

S-05 before its change set measures the same site as S-04 after for the 8 summed tasks:
- all 80 summed runs have the same completion, problem lines and bot log as S-04 `round-after.json`;
- the sweep has the same 647 layout lines on the same pages;
- the only new data is the rotating card `deployment-ends-from-ladder`.

Inputs read:
- S-05 `report.md`, `round.json`, `raw/` (90 run files, 150 sweep files), the 28 shots the report
  writes, and the log `target/s05-round-before.log`;
- S-04 `report-after.md`, `round-after.json`, `review-report.md`, `decision.md` and `triage.md`;
- `trend.md`, `adapter.json`, `baseline.json`, `scenarios/*/scenario.json` and `findings/`;
- the tools in the worktree, with `git diff`: `round.sh`, `playwright.config.ts`, and `e2e/`
  `measure.spec.ts`, `report.spec.ts`, `bot.ts`, `layout.ts`, `scenarios.ts`, `site.ts`, `debt.ts`,
  `ratchet.spec.ts`, `pages.spec.ts` and `gates.spec.ts`.

The scratch scripts are in `target/s05-review-r/` (node, read-only over the JSON).

## 1. Are the numbers right and meaningful?

Recomputed with node over `raw/`, by the rules of `report.spec.ts`:
- complete is `seen == 1` with no `wrong` and no `error`; clean is no problem at any moment; pass is
  both;
- distinct problems use `problemKey` over `path: problem`;
- summed means every adapter card but `rotating`;
- the sums are over the light runs at the gating viewports that have no error.

| number | report / trend | recomputed from `raw/` | differs |
|---|---|---|---|
| gating pass, summed | 32/32 (complete 32, clean 32) | 32/32 (32, 32) | no |
| measured pass, summed | 28/48 (complete 38, clean 28) | 28/48 (38, 28) | no |
| rotating card, gating | 0 of 4 pass, 4 complete, 0 clean | 0/4, 4, 0 | no |
| rotating card, measured | 0 of 6 pass, 6 complete, 0 clean | 0/6, 6, 0 | no |
| distinct problems | 12 summed, 25 with the rotating card | 12, 25 (13 seen only by the rotating card) | no |
| actions (sum) | 80 | 80; the rotating card adds 18, kept out | no |
| looks (sum) | 94 | 94; rotating 20, kept out | no |
| reading load max (sum) | 6500 | 6500; rotating 737, kept out | no |
| axe rules (sweep) | 0 | 0 hits in 150 sweep files; no axe line in any run | no |
| sweep, pages with a layout problem | 1440x900 2, 1280x800 2, 1024x768 4, 768x1024 4, 390x844 69 | the same | no |
| pages swept | 75, each in both themes | 75 light, 75 dark | no |
| console errors, frame problems | none, none | 0, 0 | no |
| measure time | 264 s wall, 240 tests, 915 s tasks, 127 s sweep | 264.4 s, 240, 915.2 s, 126.9 s | no |
| open S1/S2/S3 | 0/0/12 | 0/0/12 from `findings/` | no |
| per-run table rows | 90 | 90 identical (glance, right, distinct problems, bot) | no |
| metric table cells | 18 rows × 9 | 162 identical to the run files | no |

The metrics also reproduce from the bot logs, now that the run files are kept:
- actions, looks, time to act, glance median and p95, and reading load max and median;
- 0 differences in 90 runs.

`round.json` agrees with `raw/` in all 90 runs (problems and log). The adapter's `rotating` card is
kept out of the counts, the distinct problems and the sums by `SUMMED` (`site.ts`). It is kept out
of the ratchet too: `ratchet.spec.ts` loops over `SUMMED`, and `baseline.json` has the 16 summed
entries only.

Against S-04 after (`round-after.json`, the S-04 trend row):
- every trend column of the summed tasks is the same: 32/32, 28/48, 12, 0, 80, 94, 6500, 0/0/12;
- no metric cell differs, so the report rightly prints no "(S-04 n)" cell (T8 closed);
- the sweep is the same: 647 layout lines, the same pages and the same boxes per viewport.

What the numbers mean:
- **The round is a re-measurement plus one new card.** No summed number can move: the site is
  the same for the summed tasks. The S-05 trend row is a copy of S-04 after plus the rotating
  column.
- **The time is not comparable with S-04's 385 s (T12).** The report puts "264 s (S-04: 385 s
  wall)" side by side, but the sweep fell from 513 s to 127 s with `measure.spec.ts` unchanged. A
  dark sweep test opens a page and runs every axe rule at 1440x900. Here the 75 dark tests took
  31.9 s in total, 0.28 to 0.63 s each. That is too short for a scan, so the results were read
  from the on-disk cache `target/site-ux/axe/<digest>/` (inferred). `round.sh` deletes only
  `target/site-ux/measure`. The axe results stay valid: the cache is keyed by the HTML of the
  build. The 600 s bound, though, was met by a round that scanned little.
- **"0 of 4 pass" at the gating viewports does not make the gate red.** `debt.ts` marks every gate
  test of the rotating card as expected to fail (SUF-020). The report says "Gates at the gating
  viewports" and does not say this.
- **The rotating card completes "right" while its diagram is cut.** In
  `shots/deployment-ends-from-ladder-1440x900-light-09.jpg` the lifecycle box cuts the end state
  "Failed" and the state "Running" at its right edge. The caption "Ends in Failed, Refused, Stopped"
  under it is in view. So this verdict holds, but the check would pass without the caption (T13).
- `screen_only.steers` is 0 by the adapter's `metric_notes`, so it is not a measurement.
- The measured viewports still have no metrics in the report. The run files have them now (§ 4).

## 2. Findings the report misses

- **M1. The ladder page's link to the building blocks is 2,270 to 5,390 px down the page.** No
  finding names it. The rotating card scrolls the ladder before its first click:

  | viewport | scrolls | px | actions of the run |
  |---|---|---|---|
  | 1440x900 | 4 | 2,273 | 8 |
  | 1280x800 | 5 | 2,485 | 10 |
  | 1024x768 | 6 | 3,185 | 12 |
  | 768x1024 | 4 | 2,818 | 9 |
  | 390x844 | 9 | 5,391 | 19 |

  The scrolls are 5 of 8 actions at 1440x900 and 9 of 19 at 390x844 (logs of
  `raw/deployment-ends-from-ladder-<viewport>-light.json`, lines `look the link building blocks in
  the main`). The navbar's "Building blocks" is a shorter route. The card follows the ladder's own
  link, which is the reader's route from that page.
- **M2. Three finding records no longer match what the runs show.**
  - SUF-020 says "Sessions: none of the docs tasks" and "Three pages". The scenarios table was
    fixed in S-04: the sweep shows 2 pages at 1440x900 and 1280x800. The deployment lifecycle now
    breaks the contract in all 4 gating runs of the rotating card (1066 > 821 at 1440x900, 1066 >
    701 at 1280x800). At 1440x900 it cuts an end state (§ 1).
    Files: `raw/deployment-ends-from-ladder-1440x900-*.json` and `-1280x800-*.json`, moments
    "after the link ^deployment" to completion.
  - SUF-019 says "Sessions: none of the docs tasks". The rotating card starts on `/docs/ladder` and
    meets the sideways page in 6 of 6 measured runs. That is 33 problem lines at the start moment
    at 390x844, and 8 distinct problems per run at 1024x768 and 768x1024.
    File: `raw/deployment-ends-from-ladder-390x844-dark.json`, moment 0.
  - SUF-007's title still says "15 pages" at 1024x768 and "29 of 39 pages" on a phone (S-04 M3
    and S-03 M4, not fixed). The sweep shows 4 pages at 1024x768 and 69 of 75 at 390x844.
    Files: `raw/pages/*-light.json`, `layout`.

The rest of what the run files show is in an open finding:
- `gate-kpis-of-authority` fails at all 3 measured viewports, clipped by `div.as-kpis__scroll`
  (SUF-006).
- `best-variant-of-author-reviewer` and `layer-of-workspace` fail at 390x844 (SUF-007, SUF-009).
- The rotating card's boxes at 390x844 on `/docs/blocks` and the deployment page are SUF-007 and
  SUF-009.

## 3. Tool defects T1..Tn

Open defects of S-04, checked again:
- **T1. The round's time: closed for this round.** "241 passed (4.5m)" in the log, 264 s against
  the 600 s bound. But see T12: the margin rests on the axe cache.
- **T2. Raw files not returned from the build node: closed.** `report.spec.ts` lines 60-66 copy
  every run file into `raw/`. The log's return sync brought 270 files back, and `raw/` holds 90
  run files and 150 sweep files. The logs carry the words per look, and every metric recomputes
  (§ 1).
- **T3. axe-core cached per path: open.** `layout.ts` `axeOnce` keys the scan by path. A state gets
  a key of its own only for `completion` (`measure.spec.ts`, the `end-${name}` key). So an open
  menu or a later scroll reuses the first scan of the path.
- **T4. The bot scrolls up and down until its try limit: closed.** The log of
  `raw/gate-kpis-of-authority-1024x768-light.json` has `scroll 206`, `scroll -34`, then the stop
  (`bot.ts` `reach()`, the undo check). The test took 8.6 s, against 24.1 s in S-04.
- **T5. The page gate checks only page scroll: closed.** `pages.spec.ts` line 77 applies
  `overflow()`, the whole contract. `debt.ts` records the two open pages.
- **T6. The sweep is not compared with the last round: open, with no effect this round.** The
  report compares only the page count (`report.spec.ts` line 218). The sweep did not change
  (647 = 647 lines), so nothing was hidden.
- **T7. A worst-moment shot may not show its problems: open.** `report.spec.ts` lines 157-163 take
  the viewport shot of the moment. It is not scrolled to a problem box. Three of the 8 shots show
  none of their problems:
  - `shots/deployment-ends-from-ladder-390x844-dark-00.jpg` (33 problems): the page head and the
    rung stepper of `/docs/ladder`. The tables that run past the viewport are below.
  - `shots/find-harness-kpis-390x844-dark-11.jpg` (20 problems): the harness title card and lede.
  - `shots/trigger-block-lifecycle-390x844-dark-10.jpg` (16 problems): the trigger title card and
    lede.
- **T8. The "S-nn" cells compare with the last round's before-measurement: closed.**
  `report.spec.ts` line 185 reads `round-after.json` first.
- **T9. Wrong dirty flag: not reproduced, not closed.** The sync line says "at 374222d + 8 changed
  files". The worktree has 7 changed tool files and 1 new scenario card outside `rounds/`, and the
  report says "with uncommitted changes". That is right this round. The check still runs on the
  build node's copy (`report.spec.ts` line 68).
- **T10. problemKey merges every box of a class on a page: open.** `report.spec.ts` lines 82-88.
  The 12 summed distinct problems stand for 61 boxes, counting the most boxes of a key seen at one
  moment:
  - `/docs/blocks/4-agent/harness` `b10x-table-wrap`: 19 boxes, 1 problem;
  - `/docs/blocks/7-collaboration/trigger`: 14;
  - `/docs/blocks/7-collaboration/question`: 7;
  - `/docs/architectures/author-reviewer`: 6;
  - `/docs/blocks/2-intelligence/model`: 6.

  Input: `raw/find-harness-kpis-390x844-light.json`, moment 11.

New:
- **T11. The run counts of the problem list mix two units.** `report.spec.ts` lines 105-106 name
  the place of a summed run by viewport and theme only, so all summed scenarios share it. A
  rotating run's place carries its scenario name. So "(4: …)" counts places for one kind and runs
  for the other.
  Input: `/docs/blocks: scrolls sideways in its box: div.as-map__frame` is listed as 4. The run
  files show it in 14 runs at 390x844: 6 summed tasks × 2 themes, plus the rotating card × 2.
  Because of this, the list sorts the map below the ladder's 6-run lines.
- **T12. The report does not say that axe results came from the cache, and compares times
  anyway.** Files: `layout.ts` `axeOnce` (cache under `target/site-ux/axe/<digest>/`), `round.sh`
  (`rm -rf target/site-ux/measure` only), and `report.spec.ts` line 202 (the "(S-04: … s wall)"
  part).
  Input: the 75 dark sweep tests took 31.9 s, 0.28 to 0.63 s each. Each one runs every axe rule
  (`measure.spec.ts`, the sweep loop at i = 0). S-04 after summed 513 s for the sweep.
  The run records neither the scans run nor the scans read.
- **T13. The lifecycle truth reads the end states from the DOM, not from the screen.**
  `scenarios.ts`, `case 'lifecycle'`, reads `.as-life__node--terminal text` by
  `allTextContents()`. `target()` is the whole `figure.as-life`, so the figure is "in view" while
  the frame inside it scrolls sideways.
  Input: `shots/deployment-ends-from-ladder-1440x900-light-09.jpg`. "Failed" is cut at the box
  edge and the run is "right: yes". It is saved here only by the caption, which no check reads.
- **T14. The rotating card is not marked outside the gate lines.** `report.spec.ts` lines 157-163,
  266-278 and 287.
  - The first worst moment is the rotating card (33 problems), marked "(measured only)" but not
    "rotating".
  - Its two metric rows sit among the summed rows with no base and no note that the sums and the
    ratchet leave them out.
  - Input: `report.md`, § Worst moments line 1 and § Metrics rows `deployment-ends-from-ladder@…`.

Not exercised this round: `round.sh S-nn after` and the `SITE_UX_AFTER` branch of
`report.spec.ts` (no after-measurement yet). The code reads: `report-after.md`,
`round-after.json`, `raw-after/`, `shots-after/`, a "Before the change set" line from
`round.json`, and the round's trend row replaced.

## 4. Caveats to send with the round

- The 8 summed tasks were measured on the same site as S-04 after. Every summed number and the
  sweep are identical. The round's only new evidence is the rotating card.
- The rotating card is outside the trend's counts, distinct problems and sums, and outside the
  ratchet, as intended.
  - Its "0 of 4" at the gating viewports is recorded debt (`debt.ts`, SUF-020). The gate stays
    green.
  - Its "complete" at 1440x900 rests on the caption under a diagram that cuts an end state (T13).
- The measure time (264 s) is not comparable with S-04's 385 s. The axe results were most likely
  read from the cache (T12).
- The distinct-problem count understates (12 keys for 61 boxes, T10). The problem list's counts mix
  places and runs (T11).
- Three of the 8 worst-moment shots show none of their problems (T7).
- The phone cost is still in no metric of the report. From `raw/`, light, actions at 390x844
  against 1440x900:
  - `price-type-of-model`: 19 against 8;
  - `trigger-block-lifecycle`: 15 against 5;
  - `toolcall-lifecycle`: 15 against 6;
  - `find-harness-kpis`: 14 against 6;
  - the rotating card: 19 against 8.

  S-04 triage put this under SUF-003 and SUF-009.

## 5. Decision

No decision this round. The SUF-003 decision closed on its default A in S-04, and the round dir
holds no measurements of an A and a B.

Decision: no view, the round dir holds no A and B measurements and no decision is open, so no step of the order has anything to separate.
