# S-06 review: report reviewer

Verdict: **fit to send**, with the caveats of § 4. Every headline number, all 90 per-run rows and all
162 metric cells reproduce from `raw/`. Default action: send. In triage:
- record the SUF-009 and SUF-003 answers where the tools read them, and decide whether the layout
  contract exempts the layer map's box on a phone (M1, T15);
- refresh SUF-021, SUF-007, SUF-020 and SUF-006 (M2, M3);
- keep T3, T6, T7, T10 and T12 open; T15 to T17 are new.

S-06 has no change set. It measures the site of S-05 after plus the merged content of 15 block pages
(the UNMAPPED sweep). Against S-05 `raw-after/`:
- 78 of 90 runs have the same completion, problem lines, metrics and bot log;
- 12 differ only in box widths, the bot's words per look and the reading-load median:
  `trigger-block-lifecycle` at every viewport (10 runs) and `what-question-depends-on` at 390x844 (2);
- no run changed its pass, completion or clean verdict;
- the sweep has the same 482 layout lines on the same pages; 4 files changed box widths (T6).

Inputs read:
- S-06 `report.md`, `round.json`, `raw/` (90 run files, 150 sweep files), the 28 shots, and the
  round's log under `target/site-ux/`;
- S-05 `report.md`, `report-after.md`, `round-after.json`, `raw-after/`, `review-report.md`,
  `decision.md` and `triage.md`;
- `trend.md`, `adapter.json`, `findings/`;
- the tools: `round.sh`, `scripts/check-site.sh`, `playwright.config.ts`, and `e2e/` `measure.spec.ts`,
  `report.spec.ts`, `bot.ts`, `layout.ts`, `scenarios.ts`, `site.ts`, `debt.ts` and `findings.spec.ts`,
  with `git diff` from the S-05 commit.

The scratch scripts are in `target/site-ux/review-r/` (node, read-only over the JSON).

The line numbers below are those of commit `de16166`, the code that took this round's measurements.
During this review the worktree gained uncommitted edits that this round did not measure:
- `layout.ts`, `findings.spec.ts` and `adapter.json` (a `scroll_boxes` list, T15);
- the content of five block pages;
- SUF-030 to SUF-032, filed by the heuristic review after the report.

The report's 0/0/11 holds as of the report.

## 1. Are the numbers right and meaningful?

Recomputed with node over `raw/`, by the rules of `report.spec.ts`:
- complete is `seen == 1` with no `wrong` and no `error`; clean is no problem at any moment; pass is
  both;
- distinct problems use `problemKey` over `path: problem`;
- summed means every adapter card except the `rotating` one;
- the sums are over the light runs at the gating viewports that have no error.

| number | report / trend | recomputed from `raw/` | differs |
|---|---|---|---|
| gating pass, summed | 32/32 (complete 32, clean 32) | 32/32 (32, 32) | no |
| measured pass, summed | 28/48 (complete 38, clean 28) | 28/48 (38, 28) | no |
| rotating card, gating | 4 of 4 pass, 4 complete, 4 clean | 4/4, 4, 4 | no |
| rotating card, measured | 4 of 6 pass, 6 complete, 4 clean | 4/6, 6, 4 | no |
| distinct problems | 9 summed, 12 with the rotating card | 9, 12 | no |
| run counts in the problem list | 14, 14, 6, 4, then 2 each | the same runs | no (T11 stays closed) |
| actions / looks / reading load max (sums) | 80 / 94 / 6540 | 80 / 94 / 6540 over 16 runs | no |
| axe rules (sweep) | 0 | 0 in 150 sweep files; no axe line in 90 runs | no |
| sweep, pages with a layout problem | 1440 1, 1280 1, 1024 2, 768 2, 390 69 | the same | no |
| pages swept | 75, both themes | 75 light, 75 dark | no |
| console errors, frame problems | none, none | 0, 0 | no |
| measure time | 474 s wall, 240 tests, 1243 s tasks, 630 s sweep | 474.4 s, 240, 1242.9 s, 630.3 s | no |
| open S1/S2/S3 | 0/0/11 | 0/0/11 from `findings/` | no |
| per-run table rows | 90 | 90 identical | no |
| metric table cells | 18 rows × 9 | 162 identical to the run files | no |

`round.json` agrees with `raw/` in all 90 runs (completion, problems and log). The slowest test took
31 s (a light sweep page), under the 60 s bound.

What the numbers mean:
- **The S-06 trend row is the S-05 row again.** The content merged since S-05 moved only the
  trigger card's reading-load median (226.5 to 220 at 1440x900, 199 to 192 at 1280x800). Neither
  value is in a sum. The 1440x900 value is now under its base, 224.5.
- **The answers to SUF-009 and SUF-003 (both A).** No failing measured run fails only because of
  accepted behaviour.
  - The layer map's box on `/docs/blocks` at 390x844 (`div.as-map__frame`, 780 > 356) is in 14 runs:
    12 summed (6 cards × 2 themes) and the rotating card's 2.
  - Each of the 12 summed runs also has a box that is still a defect on the same page: the "Every
    block" table (`div.b10x-table-wrap`, 472 > 358, SUF-007). 10 of them also have tables on the
    block page they open.
  - `layer-of-workspace` at 390x844 (2 runs) does not complete because of the map alone: "clipped
    sideways by div.as-map__frame". Its only other problem is the "Every block" table.

  So once SUF-007 is fixed, those 12 runs fail on accepted behaviour alone. With the contract as it
  is, measured pass cannot go above **36/48** while A stands. The report still prints the map key
  as an open problem in 14 runs (T15).
- **The SUF-003 cost at the gating viewports.** 18 of the 80 summed actions are scrolls on
  `/docs/blocks`, 9 at each gating viewport. Per viewport:
  - `find-harness-kpis`, `toolcall-lifecycle` and `price-type-of-model`: 2 each;
  - `trigger-block-lifecycle`, `what-question-depends-on` and `layer-of-workspace`: 1 each.

  Under A these 18 are a lower limit on the actions sum, not debt. The SUF-003 test stays
  `test.fail` (`findings.spec.ts` lines 49-50).
- **The SUF-009 cost on a phone.** 35 of the 87 actions of the 8 summed cards at 390x844 (light)
  are scrolls on `/docs/blocks`:
  - price 10, harness 8, toolcall 8, trigger 7;
  - the bot passes the map and takes its link from the "Every block" table, up to 4,762 px down
    (`raw/find-harness-kpis-390x844-light.json`, 7 × 616 px + 450 px).

  The report shows no metric at the measured viewports, so this cost is in none of its numbers.
- **The time is not comparable with S-05's 444 s (T12, T17).** The axe-core scan changed in between
  (`layout.ts` `axeHits`: legacy mode and violations only, commit 32f79a6). The light sweep took
  494.5 s against 369.3 s for the same 75 pages, and the records do not say why.
- `screen_only.steers` is 0 by the adapter's `metric_notes`, so it is not a measurement.

## 2. Findings the report misses

- **M1. Two decided findings are still reported as open defects.**
  - SUF-009 and SUF-003 have `status: open`.
  - `S-05/decision.md` still says "Answer: open".
  - `findings.spec.ts` line 123 marks SUF-009 `test.fail(true, 'SUF-009 open')`.
  - The trend's 11 open S3 findings include both.

  Because the answer A is recorded nowhere the tools read, the report:
  - counts the map's box as a problem in 14 runs;
  - fails `layer-of-workspace` at 390x844 for a behaviour that was chosen (§ 1).

  Files: `raw/layer-of-workspace-390x844-light.json`, completion error; `findings/SUF-009.md`;
  `findings/SUF-003.md`.
- **M2. SUF-021 no longer matches the site.** Its title says 14 places; the UNMAPPED sweep left 12
  UNMAPPED markers and 5 "consumer gap" ids (before: 14 and 6):
  - authority 7, trigger 2, and 1 each on work, channel and gateway;
  - its evidence cell, the trigger page's `subject_key`, now reads plain text
    (`shots/trigger-block-lifecycle-1440x900-light-06.jpg`);
  - the trigger page still prints "(consumer gap G15)" in 2 cells of the Trigger table
    (`docs/blocks/7-collaboration/trigger.md` lines 92 and 94).
- **M3. Three records are still stale (S-05 M2, not fixed).**
  - SUF-007 says "15 pages" at 1024x768 and "29 of 39 pages" on a phone. The sweep shows 2 pages at
    1024x768, both KPI tables (`as-kpis__scroll`, SUF-006 and SUF-020), so no table page of
    SUF-007's own. On a phone it shows 69 of 75. This is the fourth round with the same stale
    counts (S-03 M4, S-04 M3, S-05 M2).
  - SUF-020 says "Three pages" at both gating viewports and "Sessions: none of the docs tasks". The
    sweep shows one page, `/docs/catalog` (1712 > 821 at 1440x900).
  - SUF-006 says 918 px and the sessions at 1024x768 and 390x844. The box is 939 px
    (`raw/pages/_docs_kpis-catalogue-light.json`), and `gate-kpis-of-authority` also fails at
    768x1024: 6 runs, not 4.

Everything else the run files show is in an open finding:
- `gate-kpis-of-authority` at the three measured viewports: SUF-006;
- `best-variant-of-author-reviewer` at 390x844 and the tables on block pages: SUF-007;
- the rotating card at 390x844: the ladder and deployment tables (SUF-007), the lifecycle box at
  415 > 356 (SUF-007) and the map (SUF-009).

## 3. Tool defects T1..Tn

Open S-05 defects, checked again:
- **T3. axe-core cached per path: still holds.** `layout.ts` `axeOnce` builds its key from the path
  plus a state (line 140). Only the completion gets a state, `end-<card>` (`measure.spec.ts` line
  67). Since 32f79a6, a worker that needs the same key waits up to 20 s for the other worker's
  result.
  Input: `raw/find-harness-kpis-390x844-dark.json`, moments 11 to 14. Four states of
  `/docs/blocks/4-agent/harness` share one scan: after the link, with "On this page" open, after a
  scroll, and after the toc link.
- **T6. The sweep is compared with the last round only by its page count: still holds, and this
  round it hid changes.** `report.spec.ts` line 218 prints "(S-05 75)", the pages swept. 4 sweep
  files at 390x844 changed box widths and kept their line count:
  - `/docs/blocks/7-collaboration/question`: a table 372 to 513 px, wider on the route of
    `what-question-depends-on`;
  - `/docs/blocks/7-collaboration/channel`: 410 to 445;
  - `/docs/blocks/6-governance/authority`: 438 to 418;
  - `/docs/blocks/7-collaboration/trigger`: 474 to 468.

  Input: `raw/pages/_docs_blocks_7-collaboration_question-light.json` against
  `S-05/raw-after/pages/` of the same name.
- **T7. A worst-moment shot may not show its problems: still holds, now 4 of 8** (S-05: 3).
  `report.spec.ts` lines 157-163 take the viewport at the moment, not scrolled to a problem box.
  These four show the page head and lede, with no box in view:
  - `shots/find-harness-kpis-390x844-dark-11.jpg` (19 problems);
  - `shots/toolcall-lifecycle-390x844-dark-11.jpg` (19);
  - `shots/trigger-block-lifecycle-390x844-dark-10.jpg` (14);
  - `shots/deployment-ends-from-ladder-390x844-dark-15.jpg` (18).
- **T10. problemKey merges every box of a class on a page: still holds.** `report.spec.ts` lines
  82-88. The 9 summed distinct problems stand for 57 boxes, counting the most boxes of a key at one
  moment:
  - `/docs/blocks/4-agent/harness`: 19;
  - `/docs/blocks/7-collaboration/trigger`: 14;
  - `/docs/blocks/7-collaboration/question`: 7;
  - `/docs/architectures/author-reviewer`: 6;
  - `/docs/blocks/2-intelligence/model`: 6.

  The rotating card adds the deployment page with 17. Input:
  `raw/find-harness-kpis-390x844-light.json`, moment 11.
- **T12. The report does not say whether axe results came from the cache: still holds.**
  `report.spec.ts` line 202 prints "(S-05: 444 s wall)" next to 474 s. The records count neither
  the scans run nor the scans read.
  Input: the 75 dark sweep tests (one full scan each). This round: median 1.43 s, 10 of 75 under
  0.7 s, 135.7 s in total. S-05 after: median 2.03 s, 12 under 0.7 s, 159.1 s. That cannot be told
  apart from a cache read. The scan itself changed between the two rounds (T17).

Closed defects, checked in passing:
- T11: the list counts runs (14 for the map key);
- T13: `scenarios.ts` `case 'lifecycle'` checks the end states drawn, against the box edges;
- T14: the rotating card is marked in the worst moments and in the metric rows.

New:
- **T15. The layout contract and the completion check count an accepted behaviour as a defect.**
  - Contract: `layout.ts` `overflow()` line 50 exempts only `pre` (adapter `contract_notes.pre`).
  - Completion: the bot scrolls only up and down. `bot.ts` `where()` (lines 100-106) and `reach()`
    (lines 289-300) give glance 2 to a target clipped by any box that scrolls sideways, an accepted
    one included.
  - Records: the finding header, `debt.ts` and `decision.md` have no "decided, keep" state the
    report reads.

  Input: `raw/layer-of-workspace-390x844-light.json`, completion `error` "clipped sideways by
  div.as-map__frame". Effects:
  - 14 runs carry the key;
  - measured pass is capped at 36/48 (§ 1);
  - the SUF-009 test can only ever be `test.fail`.

  The uncommitted `scroll_boxes` edit covers the contract part only. Unless the card's completion
  changes too, `layer-of-workspace` at 390x844 still cannot complete.
- **T16. The worst-moment list removes duplicates by card and viewport, not by page state.**
  `report.spec.ts` line 161. `find-harness-kpis` and `toolcall-lifecycle` reach the same state of
  `/docs/blocks/4-agent/harness`, so 2 of the 8 slots show one shot.
  Input: `shots/find-harness-kpis-390x844-dark-11.jpg` and `shots/toolcall-lifecycle-390x844-dark-11.jpg`
  are byte-identical (same md5).
- **T17. The report does not say what changed since the last round.** `report.spec.ts` line 194
  prints only the current commit (`de16166`). S-05 after measured `374222d` with uncommitted
  changes. In between:
  - 15 block pages under `docs/blocks/` changed (the UNMAPPED sweep);
  - the scanner changed (`layout.ts` `axeHits`: legacy mode, violations only, a lock per scan;
    `git diff 3ebdb05 de16166 -- website/e2e`).

  The only trace in `report.md` is two "(S-05 n)" cells. A reader cannot tell this round from a
  plain repeat, nor see that the time and the axe count compare two different scanners.

Not exercised this round: `round.sh S-06 after` (no change set).

## 4. Caveats to send with the round

- No change set. The summed numbers equal S-05 after; the only new input is the content of 15
  block pages. It moved the trigger card's reading-load median and a few box widths on a phone,
  and no verdict.
- SUF-009 and SUF-003 were answered A. Their records, `decision.md` and the tests do not say so
  (M1, T15). With A:
  - none of the 20 failing summed measured runs fails only because of the map;
  - 12 will, once the tables of SUF-007 fit;
  - measured pass cannot go above 36/48 under the present contract;
  - 18 of the 80 summed actions are scrolls on the map page, a lower limit and not debt.
- The time (474 s) is not comparable with S-05's 444 s: the scanner changed and cache reads are
  not recorded (T12, T17).
- The distinct-problem count understates: 9 keys for 57 boxes (T10).
- 4 of the 8 worst-moment shots show none of their problems, and 2 slots are one shot (T7, T16).
- The phone cost is in no metric of the report. From `raw/`, light, actions at 390x844 against
  1440x900:
  - `price-type-of-model`: 19 against 8;
  - `toolcall-lifecycle`: 15 against 6;
  - `trigger-block-lifecycle`: 15 against 5;
  - `find-harness-kpis`: 14 against 6;
  - the rotating card: 20 against 9.

## 5. Decision

No decision this round. The round dir holds no measurements of an A and a B. The SUF-009 decision
of S-05 was answered A, and B was never built or measured, so no step of the order has anything to
separate.

Decision: no view, the round dir holds no A and B measurements (SUF-009 was answered A in S-05 with B never built), so no step of the order separates anything.
