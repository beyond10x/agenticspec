# S-03 review: report reviewer

Verdict: **fit to send**. Every headline number reproduces from the per-run records. Default action:
send with the caveats of § 4. In triage, file M1 and M2 as findings. Fix T1 before S-04, because
S-04 adds a docs task to a round that already uses 13.0 of its 14 minutes.

Inputs read: S-03 `report.md`, `round.json`, `shots/`; S-02 `report.md`, `round.json`; `trend.md`;
`adapter.json`, `baseline.json`, `findings/`; `round.sh`, `playwright.config.ts`, `e2e/{bot,measure.spec,report.spec,layout,scenarios,site,pages.spec,ratchet.spec}.ts`;
the round's console log `target/s03/round-before.log`. `target/site-ux/measure/` does not exist in
the worktree (T2). So the per-run records are `round.json` `runs[]`: completion, problems per
moment, and the bot log.

## 1. Are the numbers right and meaningful?

How each number was recomputed: with jq over `runs[]`, using the rules of `report.spec.ts`.
- Pass means complete and clean.
- Complete means `seen == 1` with no `wrong` and no `error`.
- Distinct problems use the key of `problemKey`.
- Actions are counted from the log: each `act`, `scroll` and `open` line is 1, and `act the field` or
  `act the list` is 2.
- Looks are the `look` lines.

| number | report / trend | recomputed | differs |
|---|---|---|---|
| gating pass | 28/28 (complete 28, clean 28) | 28/28 (28, 28) | no |
| measured pass | 2/42 (complete 30, clean 2) | 2/42 (30, 2) | no |
| distinct problems | 13 | 13 | no |
| axe rules (sweep) | 0 | 0 (`sweep.axe` is `{}`) | no |
| actions (sum, light, gating) | 64 | 64 from the logs; the dark runs give the same 64 | no |
| looks (sum) | 76 | 76 from the logs; dark: 76 | no |
| reading load max (sum) | 5596 | 5596 from `metrics`; **cannot be recomputed from a run record** (T2) | not checkable |

Per run, the light gating runs also match `metrics` on actions, looks, time_to_act max and glance p95
(14 of 14 rows). No value breaks `baseline.json`:
- 0 values exceed base plus tolerance.
- 0 values are improvements the baseline has not taken.
- `reading_load.max` is 3 words over base in 10 of 14 rows, inside the 5 % tolerance.

Meaning:
- "Gating pass 28/28" covers the 7 docs tasks only. The page sweep at the same two gating widths has
  3 pages that break the layout contract (M1). Both the trend row and the gate section of the report
  are silent about them.
- S-03 can be compared with S-02 for the task runs. The measure tools (`bot.ts`, `measure.spec.ts`,
  `report.spec.ts`, `layout.ts`, `scenarios.ts`, `site.ts`) are unchanged between 81faaa9 (S-02,
  dirty) and e67e964. The set of 13 distinct problems is the same.
- S-03 cannot be compared with S-02 for the sweep. The sweep had 45 pages in S-02 and has 75 in S-03,
  so per-viewport page counts (1024x768: 25 to 54; 390x844: 36 to 70) do not compare (T6).
- `screen_only.steers` is always 0, by the adapter's `metric_notes`, because the site has no guidance
  cue. It is not a measurement.

## 2. Findings the report misses

- **M1. 3 pages break the layout contract at both gating widths.** At 1440x900 and 1280x800:
  - `/docs/blocks/9-composition/deployment`: `div.as-life__frame` 1066 > 821
  - `/docs/catalog`: `div.as-kpis__scroll` 1712 > 821
  - `/docs/scenarios`: `div.b10x-table-wrap` 920 > 823

  These are in `round.json` `sweep.layout["1440x900"]` and `["1280x800"]`. S-02 had no gating-width
  sweep entry; all three pages came after S-02. No SUF covers them; `grep` over `findings/` finds none
  of the paths. `/docs/catalog` is in `pages_checked`, yet the gate passes it (T5). By the adapter's
  `contract_notes`, only a `pre` may scroll sideways in its box.
- **M2. `/docs/ladder` scrolls sideways as a whole page.** At 1024x768 the page is 1099 > 1024, with
  23 elements past the viewport. At 768x1024 it is 799 > 768. At 390x844 it is 799 > 390, with 98
  elements past the viewport. This is worse than a box that scrolls. No SUF covers it. The page is not
  in `pages_checked`.
- **M3. What is behind +3 actions, +3 looks and +227 words against S-02.** Taken from the bot logs of
  the two rounds:
  - `find-harness-kpis` (an anchor task): the "KPIs" link in the contents of the harness page is no
    longer in view after the jump. Its glance is 3 at 1280x800 and 2 at 1440x900, so each width needs
    one more scroll (+1 action and +1 look at each gating width).
  - `trigger-block-lifecycle@1440x900`: the target moved down (scroll 607 became 661 + 189), which
    adds +1 scroll.
  - `best-variant-of-author-reviewer`: "Architectures" in the sidebar is now 305 and 405 px down
    (S-02: 46 and 146 px). At 1440x900 the first glance went from 2 to 3. The count is the same.
  - `toolcall-lifecycle`: the target is further below its contents jump (scroll 144 became 359, and
    349 became 510). The count is the same.
  - Reading load: +21 to +24 words in 10 of 14 rows. That is the sidebar entry and the layer-map card
    of the new deployment block, named in the baseline's decision.
  - The lifecycle frame on `/docs/blocks/4-agent/harness` now also scrolls sideways at 1024x768: it
    was seen in 2 runs in S-02 and 4 in S-03.

  `baseline.json` already accepted all of this with decision text before the round. The report prints
  "(S-02 n)" cells but has no sentence on it.
- **M4. SUF-007's counts are stale.** It says 15 pages at 1024x768 and 29 of 39 on a phone. The S-03
  sweep shows 54 pages at 1024x768 and 70 of 75 at 390x844 (light theme).
- M5 (seen in a thumbnail only; confirm on the full frame): in `contact-light.jpg`, the
  `toolcall-lifecycle` and `trigger-block-lifecycle` frames at 1024x768 and 390x844 show table
  columns a few characters wide, with words broken inside the word. The layout contract does not
  measure this.

## 3. Tool defects T1..Tn

- **T1. Yes, the round's time is a tool defect.** File: `website/playwright.config.ts` lines 24-27
  and 36 (`globalTimeout` 840 000 ms for a round). Input: `round-before.log`, "221 passed (13.0m)".
  - Headroom is 1.0 min (7 %).
  - The next round adds `price-type-of-model`: 10 runs, at the mean task test of 16.0 s (1122.8 s
    over 70 tests), about +40 s at 4 workers. More pages in the sweep add more.
  - When `globalTimeout` fires, measure is cut. The `report` project depends on `measure`, so it does
    not run: no report and no trend row (and `report.spec.ts:51` refuses a short run anyway).
  - The sweep takes 64 % of the summed test time: 1958.9 s of 3081.7 s for 150 tests. The causes are
    45 to 75 pages, and axe-core at 5 viewports per page and theme (S-02, T2).
  - The config comment "about 7 min at 2 workers in S-01" is stale. The S-01 review measured 2.7 min
    at 4 workers, so the round is now 4.8 times longer.
  - It ran on a remote build node (T2), so local times may differ.
  - Under `AGENTS.md` § Tests stay fast, raising the bound is not a fix. Cut the sweep's cost.
- **T2. The raw measurements are gone after the round.** Files: `ux/site/round.sh` (since fd88449,
  `pool` without `--here`) and `report.spec.ts` lines 253-261.
  - Input: the end of `round-before.log` says "return sync from <build node>: 465 back". The measure
    writes at least 766 files (546 shots and 220 JSON). `target/site-ux/` does not exist in the
    worktree.
  - `round.json` drops `moments`, the metrics of dark and measured runs, and the word count per look.
  - So no reviewer can recompute `reading_load` from a record.
- **T3. axe-core does not run at every moment (S-01 T1, not fixed).** File: `layout.ts` lines
  123-128. `axeOnce` caches results by path, viewport and theme, so a state reached later at the same
  path (an open menu) reuses the first scan. The report's Levels line (`report.spec.ts:151`) still
  says "axe-core at every moment".
- **T4. The bot scrolls up and down for 10 of its 12 tries.** File: `bot.ts` `reach()` lines 256-292.
  Input: `gate-kpis-of-authority` at 1024x768, both themes, in S-02 and S-03: `scroll -34` and
  `scroll 34` repeat 10 times.
  - The target is clipped sideways by `div.as-kpis__scroll`, and `reach()` only plans vertical
    scrolls.
  - It never stops when one scroll undoes the last one. Each moment costs an axe scan and a
    screenshot (shot index 15).
  - The error message does not say that the clip is sideways.
- **T5. The gate's page check misses a box that scrolls sideways.** File: `pages.spec.ts` lines
  72-77. At the gating widths it checks only whether the page itself scrolls sideways. It does not
  apply the layout contract that the task runs and the round sweep use. Input: `/docs/catalog` (in
  `pages_checked`) has `as-kpis__scroll` 1712 > 821 and 1712 > 701, and `task check:site` passes it.
- **T6. The report does not compare the sweep with the last round.** File: `report.spec.ts` lines
  156-159, 187-195 and 270-276.
  - There is no S-02 comparison for the page count or the pages per viewport, and no trend column.
  - Sweep problems at the gating widths are listed under "Page sweep" but not in "Gates at the gating
    viewports".
  - Input: 45 to 75 pages, and M1, are not visible in `trend.md`.
- **T7. A worst-moment shot need not show its problems.** File: `report.spec.ts` lines 116-122. The
  shot is the viewport at that moment. Input: `shots/toolcall-lifecycle-390x844-dark-11.jpg` shows
  the top of the harness page, while its 16 problems (boxes that scroll sideways) are below the fold.

## 4. Caveats to send with the round

- "Gating pass 28/28" is the 7 docs tasks only. The sweep has 3 pages that break the contract at
  both gating widths (M1), and the gate does not check that (T5).
- `reading_load` sums come from the report's own summary and cannot be recomputed from a kept run
  record (T2).
- Sweep counts do not compare with S-02, because the sitemap grew from 45 to 75 pages.
- The trend's +3 actions, +3 looks and +227 words are site changes the baseline accepted before the
  round (M3), not a regression found by it.
- The round ran in 13.0 of its 14 minutes (T1). The docs task `price-type-of-model`
  (`ux/site/scenarios/price-type-of-model`, target kind `type-row` in `scenarios.ts`) was added after
  this round was measured. It is in none of S-03's numbers and is not reviewed here.

## 5. Decision

No decision this round: the round dir holds no A and B measurements.

Decision: no view, no design decision is open in S-03.
