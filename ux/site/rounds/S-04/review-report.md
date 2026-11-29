# S-04 review: report reviewer

Verdict: **fit to send**, with the caveats of § 4. All 80 per-run rows and every headline number
reproduce from the run records. Default action: send. In triage:
- file M1 and M2;
- refresh SUF-007's counts (M3);
- fix T8, so a report's "S-nn" cells compare with the after-measurement of the last round.

S-04 measures the S-03 change set as merged into the committed site, with no change of its own:
- the trend row is the same as S-03's after-measurement;
- the per-run records differ from it in 10 of 80 runs (§ 2).

Inputs read:
- S-04 `report.md`, `round.json` and `shots/`;
- the round's console log `target/s04/round-before.log`;
- S-03 `report.md`, `report-after.md`, `round.json`, `round-after.json`, `review-report.md`,
  `decision.md` and `triage.md`;
- `trend.md`, `adapter.json`, `baseline.json` and `findings/`;
- the tools as committed at 7e9c076: `round.sh`, `playwright.config.ts`, and `e2e/bot.ts`,
  `measure.spec.ts`, `report.spec.ts`, `layout.ts` and `pages.spec.ts`.

The uncommitted tool changes in the working tree are not reviewed. `target/site-ux/measure/` does
not exist in the worktree (T2). So the run records are `round.json` `runs[]`: completion, the
problems at each moment, and the bot log.

## 1. Are the numbers right and meaningful?

All numbers were recomputed with jq over `runs[]`, by the rules of `report.spec.ts`:
- pass means complete and clean;
- complete means `seen == 1` with no `wrong` and no `error`;
- distinct problems use the `problemKey` rule;
- actions count each `scroll`, `open` and `act` line as 1, and `act the field` or `act the list`
  as 2;
- looks are the `look` lines;
- glance median and p95, and time to act, come from the look values in the log.

| number | report / trend | recomputed | differs |
|---|---|---|---|
| gating pass | 32/32 (complete 32, clean 32) | 32/32 (32, 32) | no |
| measured pass | 18/48 (complete 38, clean 18) | 18/48 (38, 18) | no |
| distinct problems | 12 | 12 | no |
| axe rules (sweep) | 0 | 0 (`sweep.axe` is `{}`) | no |
| actions (sum, light, gating) | 80 | 80; the dark runs give the same | no |
| looks (sum) | 94 | 94; dark: 94 | no |
| reading load max (sum) | 6493 | 6493 from `metrics`; no run record has word counts (T2) | not checkable |
| open S1/S2/S3 | 0/1/9 | 0/1/9 from `findings/` | no |
| per-run table rows | 80 | 80 identical (completion, right, distinct problems, bot) | no |

The light gating runs also match `metrics` on actions, looks, time-to-act max, glance median and
glance p95 (16 of 16 rows). Against `baseline.json`:
- No value breaks its tolerance.
- `reading_load.median` is +9 words over base, inside the 5 % tolerance, in 3 rows:
  `find-harness-kpis` at 1440x900 (331, base 322) and 1280x800 (311, base 302), and
  `toolcall-lifecycle` at 1440x900 (329, base 320).
- These are the only metric values that differ from S-03's after-measurement. Both tasks end on the
  harness page, whose specification changed in this commit (`blocks/4-agent/harness.yaml`).

What the numbers mean:
- **The site measured is the committed tree, not a dirty one.** The report says "with uncommitted
  changes", and `round.json` `commit` is `7e9c076+dirty`. But both syncs to the build node in the
  log say "at 7e9c076 + 0 changed files". Every file the worktree now shows as changed was written
  after those syncs (06:18 to 06:29; the syncs ran just after 06:15). The flag is wrong (T9).
- **S-04 compares with S-03's after-measurement, not with S-03's `report.md`.**
  - The measure tools did not change from e67e964 to 7e9c076: `git diff --stat` touches no file
    of `bot.ts`, `measure.spec.ts`, `report.spec.ts`, `layout.ts`, `playwright.config.ts` or
    `round.sh`.
  - The task set is the same 8 tasks, at 80 runs.
  - The report's "(S-03 n)" cells compare with S-03's before-measurement (T8). So the cells
    "trigger-block-lifecycle@1440x900 5 (S-03 6)", "6 (S-03 7)", "224.5 (S-03 209)" and
    "trigger-block-lifecycle@1280x800 197 (S-03 192)" are no change against S-03 after. They are
    the change set of S-03.
- **The sweep compares with S-03 after, and it got worse where no count shows it.**
  - Same 75 pages.
  - Same pages per viewport: 1440x900 3, 1280x800 3, 1024x768 54, 768x1024 5, 390x844 70.
  - The problem lines rose from 788 to 793 (M1). No count moves (T6, T10).
- **"Gating pass 32/32" covers the 8 docs tasks only.** At both gating widths the sweep still has
  3 pages that break the layout contract (SUF-020, open). The gate section of the report does not
  name them (T5, T6).
- `screen_only.steers` is 0 by the adapter's `metric_notes`. The site has no guidance cue, so it
  is not a measurement.
- The measured viewports have no metrics in the report or in `round.json` (T2). A phone costs 2 to
  3 times the actions of a gating width, and no number shows it (M2).

## 2. Findings the report misses

- **M1. New and wider sideways-scrolling tables on 6 block pages, hidden by every count.** Diff of
  `sweep.layout` against S-03 `round-after.json`. New boxes:
  - `/docs/blocks/4-agent/harness` at 390x844: a new `b10x-table-wrap` 382 > 358.
  - `/docs/blocks/9-composition/deployment` at 1024x768: a new table 530 > 511. At 390x844: two
    new tables, 530 > 358 and 449 > 358.

  Wider boxes, all at 390x844:
  - `/docs/blocks/5-work/work`: 371 to 400;
  - `/docs/blocks/8-place/workspace`: 386 to 419;
  - `/docs/blocks/8-place/resource`: 477 to 482.

  One box got narrower: `/docs/blocks/7-collaboration/question` 519 to 516, at 1024x768 and
  390x844.

  The task runs show the harness box at every moment on that page:
  - `find-harness-kpis` 390x844: 5 new problem lines per theme;
  - `toolcall-lifecycle` 390x844: 6 per theme.

  The distinct count stays 12 (T10), and so does the page count per viewport (T6). The cause is
  this commit's specification changes to harness, deployment, work and workspace. SUF-007 covers
  the class but not these instances.
- **M2. On a phone the four tasks through the layer map or a block page cost 2 to 3 times their
  gating actions.** Recomputed from the light logs (actions at 390x844 against 1440x900):

  | task | 390x844 | 1440x900 |
  |---|---|---|
  | `price-type-of-model` | 19 | 8 |
  | `find-harness-kpis` | 14 | 6 |
  | `toolcall-lifecycle` | 15 | 6 |
  | `trigger-block-lifecycle` | 15 | 5 |

  - In `price-type-of-model` the bot scrolls `/docs/blocks` nine times by 616 px plus 173 px, about
    5,700 px, before the `model` card is on the screen. On `model` it then scrolls 4 × 616 + 578 px
    to reach the `TokenPrice` link.
  - These runs complete, so they show as "done" with no cost.
  - SUF-003 (the map is taller than a screen) names 1440x900 only. Its decision is open, with A as
    the default. It does not carry these phone numbers, which would weigh in that decision.
- **M3. SUF-007's counts are still stale (S-03 M4, not fixed).** The title says "15 pages" at
  1024x768 and "29 of 39 pages" on a phone. The S-04 sweep shows 54 pages at 1024x768 and 70 of 75
  at 390x844 (light theme).

The rest of what the run records show is in an open finding:
- `gate-kpis-of-authority` fails at all 3 measured viewports: SUF-006.
- `best-variant-of-author-reviewer` and `layer-of-workspace` fail at 390x844: SUF-007 and
  SUF-009.
- `/docs/ladder` scrolls sideways as a whole page: SUF-019.

## 3. Tool defects T1..Tn

- **T1. The round's time: open, less acute.** Files: `website/playwright.config.ts` line 34
  (`globalTimeout` 840 000 ms for a round), and `ux/site/round.sh` (`pool --timeout 15m`).
  Input: `round-before.log`, "231 passed (12.2m)"; the whole `round.sh` took 13:56.
  - Headroom under the 14-min bound is 1.8 min (13 %). S-03 had 1.0 min.
  - S-04 ran 10 more tests than S-03 (231 against 221) and took 0.8 min less. So the bound depends
    on the load of the build node more than on the test count.
  - Summed test time is 2893.5 s:
    - the 150 sweep tests take 1709.6 s (59 %); in S-03 they took 1958.9 s;
    - the 80 task tests take 1183.9 s (mean 14.8 s).
  - The config comment "about 7 min at 2 workers in S-01" (line 26) is still stale.
  - A round cut by `globalTimeout` writes no report: `report` depends on `measure`, and
    `report.spec.ts` refuses a short run.
- **T2. The raw measurements are not returned: confirmed.** File: `ux/site/round.sh`, with `pool`
  running Playwright on the build node. Input: the log's last sync, "29 back". That is the 26
  round shots, `report.md`, `round.json` and `trend.md`; `target/site-ux/` holds only
  `build.digest`.
  - `round.json` keeps no `moments` and no word counts per look.
  - It keeps no metrics for dark or measured runs (`report.spec.ts` line 234).
  - So `reading_load` cannot be recomputed, and M2 had to be counted from logs.
- **T3. axe-core is cached per path: confirmed.** File: `website/e2e/layout.ts` lines 123-135.
  Input: the code at HEAD.
  - `axeOnce` keys its on-disk cache by build digest, viewport, theme and path. A state gets a key
    of its own only for `completion`.
  - So an open menu or a later scroll on the same path reuses the first scan.
  - The report's Levels line still says "axe-core at every moment".
- **T4. The bot scrolls up and down until its try limit: still present.** S-03 listed it; the
  brief does not list it as open. File: `website/e2e/bot.ts` `reach()`, lines 254-292 (loop at
  256). Input: S-04 `gate-kpis-of-authority` 1024x768, both themes.
  - After `scroll 556` and `scroll 212` the log has `scroll -34` and `scroll 34` five times each.
  - The run then fails with glance 2.
  - Each try costs an axe check and a shot: the test takes 24.1 s, against 11.7 s at 1440x900.
- **T5. The page gate checks only page scroll: confirmed.** File: `website/e2e/pages.spec.ts`
  lines 72-77. Input: `/docs/catalog` is in `pages_checked`, yet the sweep shows
  `div.as-kpis__scroll` 1712 > 821 at 1440x900 and 1712 > 701 at 1280x800.
- **T6. The sweep is not compared with the last round: confirmed.** File: `report.spec.ts`, the
  sweep section (lines 95-106 and 187-195) and the trend row (lines 268-278). Input: M1.
  - The `sweep.layout` problem lines rose from 788 to 793 against S-03 after.
  - Pages per viewport and every trend column are the same as S-03's, so neither shows it.
- **T7. A worst-moment shot may not show its problems: confirmed.** File: `report.spec.ts` lines
  116-122. Input: `shots/find-harness-kpis-390x844-dark-11.jpg`, listed with 20 problems.
  - It shows the head of the harness page: breadcrumb, title card, block summary and the lede.
  - All 20 problems are tables and a diagram below the fold.
- **T8. The "S-nn" cells compare with the before-measurement of the last round.** File:
  `report.spec.ts` lines 142-143 and 214. They read `rounds/S-03/round.json` and never
  `round-after.json`. But the S-03 row of `trend.md` holds the after values (80/94/6493).
  - Input: `trigger-block-lifecycle@1440x900` reads "5 (base 5) (S-03 6)", while S-03
    `round-after.json` has 5.
  - Four cells show a change that the last round's trend row does not have (§ 1).
- **T9. The dirty flag is wrong.** File: `report.spec.ts` line 46. It runs `git status` where
  Playwright runs, on the build node's copy.
  - Input: `round.json` `commit` is `7e9c076+dirty`, while the log's syncs say "at 7e9c076 + 0
    changed files".
  - Every locally changed file was written after the sync.
  - The report names the wrong measured tree. A reader would think the uncommitted change was
    measured.
- **T10. A new box of an existing class on a page adds no distinct problem.** File:
  `report.spec.ts` lines 60-66 (`problemKey`). The key drops the sizes of a box, so that one defect
  seen at several widths counts once (S-02, T6). As a side effect, a second table on the same page
  becomes the same key.
  - Input: the new `b10x-table-wrap` 382 > 358 on `/docs/blocks/4-agent/harness` (M1).
  - It appears in 22 moment lines of 4 runs.
  - The distinct count stays 12.

## 4. Caveats to send with the round

- S-04 measured the committed site at 7e9c076, not a dirty tree (T9). It has no change set of its
  own. It is a re-measurement of S-03's change set after the merge, plus this commit's
  specification changes.
- The "(S-03 n)" cells compare with S-03 before (T8). Against S-03 after, the only metric changes
  are `reading_load.median`:
  - +9 words on `find-harness-kpis` at both gating widths;
  - +9 words on `toolcall-lifecycle` at 1440x900;
  - all inside the baseline tolerance.
- "Gating pass 32/32" is the docs tasks only. 3 pages still break the contract at both gating
  widths (SUF-020), and the gate does not check them (T5).
- The sweep got worse on 6 block pages (M1), and no count in the report or the trend shows it (T6,
  T10).
- The phone costs of M2 are not in any metric: the measured runs keep none (T2).
- `reading_load` cannot be recomputed from a kept record (T2).
- The round took 12.2 of its 14 Playwright minutes (T1).

## 5. Decision

No decision this round. The decision on SUF-003 is open, but B was not built, so the round dir
holds no measurements of B to compare with A.

Decision: no view, B (the layer map in two columns) was not built or measured in S-04, so no step of the order can separate A and B.
