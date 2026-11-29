# S-06 triage

Inputs: `report.md` (before), `review-heuristics.md` (8 pass, 8 partial, 0 fail; filed SUF-030,
SUF-031, SUF-032), `review-report.md` (fit to send; every headline number reproduces from `raw/`;
M1 to M3, T3, T6, T7, T10, T12 still open, T15 to T17 new).

## Caveats

- The site had changed since S-05 after: 15 block pages (the ess 0.99.19 regeneration) and the
  axe-core scan (32f79a6), so the before-measure is not the S-05 after-measure (report review T17).
  Every pass verdict was the same as S-05 after.
- Answers taken in: SUF-009 A (S-05 decision; the frame scrolls in its box on a phone) and SUF-003
  A (S-04 decision). Both close by decision; their tests stay as the record of the decision.
- No recordings and no survey: confidence 2 means two of the run files, the sweep, the report
  review and the heuristic review agree.
- The host was loaded during the round (load average up to 127): test times and the gate's step time
  vary by tens of seconds between runs.

## Did the last change sets move their metrics?

| change set (S-05) | target metric | S-05 after | S-06 before | moved? |
|---|---|---|---|---|
| SUF-020 deployment lifecycle top to bottom | the SUF-020 deployment tests; rotating card at the gating viewports | green; 4 of 4 | green; 4 of 4 | held |
| SUF-019 ladder tables | the SUF-019 test; rotating card at 1024 and 768 | green; pass | green; pass | held |
| SUF-022 filters in words | the SUF-022 test | green | green | held |
| SUF-025 result count 14 px | the SUF-025 test | green | green | held |
| SUF-028 sidebar label | the SUF-028 test | green | green | held |

## Priority

`priority = severity weight x frequency x confidence / cost`; frequency = task runs affected over
the 90 task runs (9 cards x 5 viewports x 2 themes), from `raw/`.

| finding | sev | freq | conf | cost | priority |
|---|---|---|---|---|---|
| SUF-009 map frame on a phone (answered A) | S3 | 14/90 | 2 | S | 0.31 (decided: tool fix T15, below) |
| SUF-021 UNMAPPED and gap ids | S3 | 10/90 (trigger card) | 2 (heuristic review, report review M2) | S | 0.22 |
| SUF-029 ladder's link to the blocks | S3 | 10/90 (rotating card) | 2 (run logs, heuristic review) | S | 0.22 |
| SUF-026 tables on a phone | S3 | 16/90 | 2 (runs, sweep) | M | 0.18 (decision; anchor find-harness-kpis) |
| SUF-031 sidebar's current page below the fold (new) | S3 | 16/90 (4 cards at the gating viewports) | 1 | S | 0.18 (needs a decision, see 4.) |
| SUF-030 lifecycle names under 14 px (new) | S3 | 30/90 (toolcall, trigger, rotating) | 1 | M | 0.17 |
| SUF-006 KPI table at 1024 and below | S3 | 6/90 | 2 (runs, sweep) | M | 0.07 |
| SUF-032 long contents lists (new) | S3 | about 10/90 | 1 | M | 0.06 |
| SUF-027 lifecycle labels collide | S3 | 10/90 | 1 | M | 0.06 |
| SUF-020 catalog table, SUF-012, SUF-014 | S3 | 0 to few | 1 | | below 0.05 |

No S1 finding. SUF-030's cost is M, not the review's S: 14 px names need new measures of the
drawing (`Lifecycle.tsx`), which turn wider lifecycles to the top-to-bottom layout sooner.

## Change set (4) and the decision

1. SUF-021: the docs generator writes `UNMAPPED:` as "**Not specified yet:**" and drops the
   consumer gap ids (`crates/agenticspec-docs/src/md.rs`); 5 pages regenerated. Asset:
   `crates/agenticspec-docs/tests/markers/mod.rs`, 2 tests, red then green.
2. SUF-029: the ladder's opening paragraph links the building blocks. Asset: the SUF-029 test,
   red (first link 3,129 px down) then green.
3. SUF-030: lifecycle state and transition names at 14 px, the drawing's measures to match.
   Asset: the SUF-030 test, red (12.5 and 11 px) then green.
4. SUF-006: below 939 px of catalogue width the kind, unit and better columns fold into the first
   cell. Asset: the SUF-006 test, widened to 768x1024 and to the folded words, red then green.
   Target: gate-kpis-of-authority at 1024x768 and 768x1024.

Decision (`decision.md`): SUF-026, B built behind the flag `?tables=rows` (each row a block below
997 px); its test red on A, green with the flag. Default A until S-07 measures both.

Taken out again: SUF-031. Built (the sidebar's box scrolls to the open page's link; its test red,
then green), it made `reading_load.max` and `.median` of gate-kpis-of-authority at 1280x800 worse
than the tolerance (219 to 233, 211 to 224.5), so it is a change with a trade-off and needs a
decision; S-06 holds its one decision for SUF-026. SUF-031 is S-07's decision; its test is written
and marked open. With it out, SUF-006 is next by priority.

## Tool fixes beside the change set

- T15, the contract part (report review): the adapter's `scroll_boxes` lists the boxes a decision
  lets scroll; the layout contract accepts the layer map's frame up to 599 px (SUF-009 A). Not
  done: the completion part (the bot does not scroll a box sideways).
- T12: each run file counts its axe-core results as scanned, read from a scan of the same run, or
  read from the cache of an earlier run; the report prints the three counts beside the time and
  says when the time is not comparable (`layout.ts` `axeScans`, `measure.spec.ts`,
  `report.spec.ts`, `playwright.config.ts` `SITE_UX_STARTED`).
- M1, M3: SUF-003 and SUF-009 closed by decision, S-05 `decision.md` answered; SUF-007 and
  SUF-021 counts brought up to date.
- Not done: T3, T6, T7, T10, T16, T17.
- The site gate on a loaded host (added to the round's scope): de16166's `check:site` went red at
  44 % CPU pressure with no slower step. Locally the Playwright step is now held to 400 s of CPU
  time of every process of the step (`scripts/cpu-budget.sh`, a transient systemd scope; budget in
  `website/e2e/forge.json`), with a wall bound of 480 s for a hang; the forge keeps 120 s of wall
  time. Measured on a build node: this change set 327, 338 and 340 s of CPU (wall 126, 121 and
  132 s at load 5 to 38, all green); 712f434's specs 461, 455 and 452 s (red: over by 52 s).
  `times` alone counted 75 s of the 327: a browser's processes are not waited for by their parent.
  Not kept: the CPU-time budget changes what the rule of a 120 s step means and waits for the
  owner's word. At integration the step went back to 120 s of wall time and became a slot job of
  its own holding one slot per worker (`reserve` in `scripts/pool.sh`); `cpu-budget.sh` is removed.

## Measured after the change set

`report-after.md`, `round-after.json`, `raw-after/`; the trend row of S-06 is this run.

| column | before | after |
|---|---|---|
| gating pass (summed) | 32/32 | 32/32 |
| measured pass (summed) | 28/48 | 32/48 |
| distinct problems (summed) | 9 | 8 |
| axe rules (sweep) | 0 | 0 |
| actions / looks (sum) | 80 / 94 | 80 / 94 |
| reading load max (sum) | 6540 | 6540 |
| open S1/S2/S3 | 0/0/11 | 0/0/8 (closed SUF-003, 006, 009, 021, 029, 030; filed SUF-030, 031, 032) |
| rotating pass, gating / measured | 4/4, 4/6 | 4/4, 4/6 |
| sweep pages with a layout problem, 1440 / 1280 / 1024 / 768 / 390 | 1 / 1 / 2 / 2 / 69 | 1 / 1 / 1 / 1 / 69 |
| measure wall time (bound 600 s) | 474 s | 459 s (562 axe results scanned, 492 shared, 142 from the cache) |

- Change 4 moved its target: gate-kpis-of-authority passes at 1024x768 and 768x1024 (4 runs), and
  the KPI catalogue left the sweep at both. At 390x844 it still fails (4 columns in 356 px).
- The 16 failing summed runs are all at 390x844: 14 on a Markdown table box (SUF-026, the
  decision: the "Every block" table of /docs/blocks in 12 of them, a block or architecture page's
  own tables), 2 of gate-kpis-of-authority (SUF-006's phone part). layer-of-workspace's 2 also
  cannot complete under SUF-009 A: the card and its layer label are never on the screen together.
- Changes 1 to 3 have their tests as targets; no ratchet key moved beyond its tolerance.
