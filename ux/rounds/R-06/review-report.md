# R-06 review: report reviewer

Verdict: not fit to send as is. Every number in `report.md`, its decision table and the R-06 trend
row recomputes exactly from the 100 raw run files. Two things in it mislead:

- The header says the app is "374222d with uncommitted changes" and lists 9 files of `ui/app/src`.
  None of them is in the measured build: A is commit 374222d exactly. It also lists `layout.ts`,
  `gates.spec.ts` and `findings.spec.ts` among the tools in effect, and they were not in effect
  (T32).
- The trend row goes from 21, 29, 1970 to 29, 39, 2343 and from 24/24 to 28/28 because refused-call
  joined the summed set. Every run the two rounds share is identical. Neither the row nor the report
  says so (T33).

The 90 runs shared with R-05 match `ux/rounds/R-05/raw-after/` on metrics, bot log, completion and
problems. So this measure adds only the new rotating card, quiet-session. That card shows three
things no tool caught (§ 2).

Default action: send the round with § 4 attached and with no re-run of the measure. In triage, file
§ 2 items 1 to 3. Before the after-measure, fix T32 and T33, and write refused-call into the
baseline, or the ratchet fails (T34). Decision R-03-D1: A (§ 5). R-05-D1 has no built B, so it gets
no decision this round.

Sources:

- the 100 run files in `ux/rounds/R-06/raw/`, byte-equal to `target/ux/measure/R-06/*.json` (`cmp`);
- the 378 frames in `target/ux/measure/R-06/shots/`;
- the round log `target/ux-r06/round-before.log` (101 passed, 4.4 min, built at its start);
- the measured build `target/ux-r06/www-before/` (`index-DnMvBhAK.js`);
- the measured tools: `git show HEAD:<path>` plus `target/ux-r06/measured-tools.diff`;
- `ux/rounds/R-05/` (report-after.md, round-after.json, raw-after/, review-report.md, triage.md,
  decision.md), `ux/rounds/trend.md`, `ux/baseline.json`, the eight scenario cards, `ui/fixtures/`;
- `ux/findings/UXF-001.md` to `UXF-032.md`.

The measured build is commit 374222d with no change in `ui/app/src`:

- The bundle has none of the uncommitted code: no `measureText`, no `data-session`, no
  `CSS.escape`. It still has the old `tickEnds` with `e.label.length*6.7`.
- The build ran at the start of the round, about 08:13:05. The first edit in `ui/app/src` is at
  08:13:46 (`format.test.ts`), and the last at 08:16:27.
- The probe reads the same bundle file (`probe-quiet.json` `bundle`).

The measured tools are as stated, with two remarks:

- `layout.ts` (08:14:56), `gates.spec.ts` (08:15:01) and `findings.spec.ts` (08:16:42) changed
  while the measure ran. The workers had loaded `layout.ts` at 08:13. The proof: the new overlap
  rule in the worktree's `layout.ts` fired twice on every session view in the session's later gate
  run (`target/ux-r06/gate-write1.log`, 104 lines "svg texts print over each other", on the lane
  labels, which the uncommitted `Timeline.vue` does not touch). The 100 raw runs have 0 problems.
- `measured-tools.diff` leaves out the new card's file. `ux/scenarios/quiet-session/scenario.json`
  is untracked, so `git diff` does not show it (mtime 08:12:37, before the build).

The scratch files are in `target/ux-r06/review-report/`:

- `recompute.sh` with `recompute.out` (jq);
- `rows-check.sh` with `rows-check.out`: the report's tables against raw/, and every run against
  R-05's raw-after/;
- `decision.out` (A against B at every viewport);
- `keyboard.config.mjs` with `keyboard.log`: the measured `keyboard.spec.ts` on the measured build,
  10 tests, 3.0 s;
- `probe.config.mjs` and `specs/`, with `probe*.json`: hermetic Playwright on the measured build
  (`UX_WWW`), 4 tests, 2.8 s and 2.7 s;
- the 3x crops `crop-quiet-*.png`.

This round has no people, no survey, no operator notes, no round README and no paid level. I used
`round.json` only for comparison.

## 1. Are the numbers right and meaningful?

| number in report.md | report | recomputed from raw/ | differs |
|---|---|---|---|
| runs | 32 + 48 on A, 8 + 12 on B | 100 files: A 32 + 48, B 8 + 12 | no |
| A gating complete / clean | 32 / 32 | 32 / 32; no `completion.error` | no |
| A measured complete / clean | 48 / 48 | 48 / 48 | no |
| B gating, B measured | 8 / 8, 12 / 12 | the same | no |
| run tables (92 rows) | as printed | the same 92 rows (`rows-check.out`) | no |
| problems seen | none | 0 problems in 100 runs | no |
| metric table (16 rows x 9 keys) | as printed | equal | no |
| What moved | 10 quiet-session runs new | 90 runs identical to R-05 raw-after, 10 new | no |
| decision table (gating, light) | 11 rows | the same 11 rows; 1440x900 equal on every key | no |
| trend R-06 | 7, 28/28, 42/42, 0, 29, 39, 2343, 0/0/9 | the same; on R-05's six scenarios: 24/24, 36/36, 21, 29, 1970 | no |

What each number means this round:

- **A equals R-05's last measure.** Each of the 90 shared runs matches on metrics, log, completion
  and problems. So R-05's change set held. Here is triage rule 4 for R-05's set:

  | change | target | R-06 |
  |---|---|---|
  | UXF-031 tiles | failing-check@1024x768 glance_cost.p95 3 to 2 | 2, still 1 scroll of 40 px |
  | UXF-025 phone event log | refused-call@390x844 right | right in both themes |
  | UXF-019 phone lane | agent-lane@390x844 actions 3 to 2, p95 2 to 1 | 2 and 1, no scroll |
  | UXF-026 "1 refused" | none in the ratchet | the card's route still takes the filter: 5 actions, 3 scrolls at 390x844 |

- **The trend row's sums are on a new set.** refused-call is a fixed card now, and quiet-session
  rotates. On R-05's six scenarios the row would read 24/24, 36/36, 21, 29, 1970, the same as R-05.
  The +8 actions, +10 looks and +373 words are refused-call's 4 + 4, 5 + 5 and 204 + 169 (T33).
- **refused-call's numbers measure the card's route, and now they enter the sums and the ratchet.**
  The route takes the Decisions filter with the bot's minimum scroll: actions 4, looks 5,
  `glance_cost.p95` 3 at both gating viewports. The "1 refused" link built in R-05 is not on the
  route. A baseline written from these numbers fixes the long route as the standard.
- **quiet-session (the new rotating card) measures little.**
  - Its route is failing-check's first step: open a row, read a check.
  - At 1920 to 1024 px the target is in view right after the session opens: actions 1, looks 2.
  - At 390x844 the bot needs 1 scroll of 226 px (`glance_cost.p95` 3).
  - Its truth reads only whether the check row contains "Passed". The card's first expectation, "a
    session without tool calls still reads as finished, not as broken or empty", is checked by
    nothing (T36).
  - The three things it does show are in § 2.
- **The gates.** Gate 1 and 2 run at every moment of every run, the same contract and axe-core as
  `gates.spec.ts`: 0 problems on A and B. The keyboard half of gate 5 passes 10 of 10 on the
  measured build, quiet-session and both B runs included (1440x900 light only; `keyboard.log`). I
  did not run `gates.spec.ts` itself: the worktree's copy is not the measured one, and its light
  runs write `target/ux/metrics`.
- **The ratchet would be red with the measured adapter.** refused-call is now in the ratcheted set
  (`ratchet.spec.ts:17`), and `ux/baseline.json` has no refused-call entry. So the ratchet fails on
  "refused-call@1440x900: not in the baseline" and the same at 1280x720. Its metrics are in
  `target/ux/metrics/` already. The report prints "(no base)" for refused-call just as for the
  rotating card, which is not ratcheted (T34).
- **No signal:**
  - `screen_only.steers` is 0 in all 100 runs.
  - `glance_cost.median` is 1 everywhere except refused-call at 390x844.
  - Light and dark are equal on every metric of every run.
  - `layout_shift` is cumulative (T12).

## 2. Findings the report misses

1. **On the session page of Read the logs at 1024x768, the timeline's last two time labels print
   over each other.**
   - "11:00:09" overlaps "11:00:10" by 11.5 px (`probe-ticks.json`).
   - Frames: `target/ux/measure/R-06/shots/quiet-session-1024x768-light-02.jpg` and `-dark-02.jpg`.
     3x crop: `crop-quiet-1024x768.png`. At 1280x720 they stand 15 px apart (`crop-quiet-1280x720.png`).
   - Its embed page overlaps by 8.0 px at 1024 px.
   - Seen on quiet-session at 1024x768 (measured only), both themes: 2 of 100 runs.
   - UXF-027 names only the embed page of Port the store at 1280x720 and 1440x900. Its test
     (`findings.spec.ts` UXF-027, `target/ux-r06/set-red.log`) checks only ses-demo-0001 from 1280
     to 1480 px. The measured contract has no overlap rule, so the run counts as clean.
2. **A passed check prints its rule as if it were the outcome.**
   - The card's target row reads "Waiting on human · Passed · the main agent waited more than 30
     minutes for the human" (`probe-quiet.json`).
   - Two cards to its left, the tile reads "Waiting on a human 0% · 0 s"
     (`shots/quiet-session-1440x900-light-02.jpg`).
   - Every passed check reads the same way: "Refused then retried · Passed · a call a hook refused
     was asked for again unchanged", and "Cache bust after idle · Passed · a turn after an idle gap
     over 5 minutes wrote the whole context again" (`probe-checks.json`).
   - The run is "right" because the truth reads only the word "Passed".
   - Seen on quiet-session in all 10 runs, and in every Checks card that has a passed check. It is
     copy, so no check sees it.
   - UXF-012 (closed) dealt with the count, not this line.
3. **Nothing tells a quiet session that ended from one that broke or is still running.**
   - The list and the session page have no state word (`probe-quiet.json` `statusWords`: only
     "Running cost").
   - The page shows "Live" in the top bar, "1 min ago" on the list, and Tool calls 0.
   - The only lane of the timeline is empty: a baseline and the prompt mark, with no context band.
     The tiles say 1 turn, 9K context and 10 s of agent work (`crop-quiet-lane-1440.png`).
   - The card's first expectation fails on reading, and no metric sees it.
   - Seen on quiet-session at every viewport, both themes.

Not missed:

- UXF-024: the head reads "Nov 20, 11:00 – 11:00" on Read the logs too, in all 10 quiet-session
  runs, so that finding now shows on 2 cards.
- UXF-013: failing-check at 1280x720 still takes 1 scroll.
- UXF-022, UXF-024 and UXF-027: their tests are red on the measured build
  (`target/ux-r06/set-red.log`).

## 3. Tool defects

Status against the measured tools (HEAD plus `measured-tools.diff`):

| defect | status in R-06 | evidence |
|---|---|---|
| T6 steers never counted | not changed | `bot.ts:106` `steers = 0`, never incremented; 0 in 100 runs. The worktree's `gates.spec.ts` (`measuredOnly`) is work in progress, not measured |
| T11 contact sheet | not fixed | `report.spec.ts:142-155`: completion frames of A only, title "completion frames" |
| T12 cumulative layout_shift | documented, not changed | `bot.ts` `shiftObserver`; `adapter.json` `metric_notes` |
| T24, worst-moment half | not changed, and empty this round | `report.spec.ts:134-140` picks only moments with a problem or an incomplete run. With 0 problems, "Worst moments: none", and the round keeps no frame of its hardest moments (refused-call's 3 scrolls at 390x844, quiet-session's scroll) |
| T27 vertical svg text | fixed | 0 problems in 100 runs |
| T28 report names the changed files | fixed, but read at the wrong time | T32 |
| T29 trend pass counts | fixed | R-06's 28/28 and 42/42 leave out quiet-session; see T33 for a set that changes |
| T30 a false truth records no reason | open | `measure.spec.ts:79` (HEAD). No run is "right no" this round, so it costs nothing here. A fix (`whyNot`) is in the worktree, not measured |
| T31 ratchet and rotating card | fixed for the rotating card | `ratchet.spec.ts:17`; see T34 for a card that becomes fixed |
| timeline's 6.7 px a character | open in the measured build | It is app code, not a tool: `Timeline.vue:37-38` at HEAD; the bundle has `e.label.length*6.7`. The uncommitted `Timeline.vue` measures with a canvas and keeps 6.7 as a fallback; not measured |
| findings rule and `found_on` | open | `records.spec.ts:45` checks only that the key exists; any value, even an empty one, passes. Today the values are A 23, both 10, B 1, all valid. The worktree's `records.spec.ts` is being changed; not measured |

New:

- **T32** `ui/app/e2e/report.spec.ts:78-88,173-178`: the commit, "with uncommitted changes" and the
  two file lists come from `git status` at the end of the report step. The build and the measure
  happened earlier.
  - Input: R-06's report lists 9 `ui/app/src` files and `layout.ts`, `gates.spec.ts`,
    `findings.spec.ts`. None of them was in the build or the measure (bundle markers above; 0
    problems against a rule that fires on every session view). `round.json` says
    `374222d+dirty`.
  - The report's own sentence, "A number that moved with no change in the app moved with these",
    points the reader at files that moved nothing.
  - Record the state when `scripts/ui-build.sh` runs (status plus a digest of `ui/app/src`), and
    when the measure starts for the tools.
- **T33** `ui/app/e2e/report.spec.ts:318-333` and `round-lib.ts:83-88` (`summed`, `TREND_HEAD`):
  when the summed set changes, nothing marks it.
  - The row names the set's count, not its scenarios. The report never says which card rotates or
    which card became fixed.
  - Input: trend R-05 (6: 24/24, 21, 29, 1970) against R-06 (7: 28/28, 29, 39, 2343). Every shared
    run is identical.
  - A swap of one card for another at the same count would not show at all.
- **T34** `ui/app/e2e/round-lib.ts:25` (`cell`) with `report.spec.ts:209`: "(no base)" reads the same
  for a rotating card, which the ratchet skips, and for a fixed card missing from the baseline,
  which makes the ratchet fail (`ratchet.spec.ts:89-91`).
  - Input: refused-call@1440x900 and @1280x720 "(no base)" in `report.md`, with
    `adapter.json` `rotating: ["quiet-session"]` and no refused-call entry in `ux/baseline.json`.
- **T35** `ui/fixtures/sessions.json`: all three sessions have the same `names` tail, "model-demo-large
  bash read edit".
  - The search "model-demo-small" finds no row, though Read the logs runs that model
    (`agents.json`; its page says model-demo-small).
  - The search "bash" finds Read the logs, which made no tool call (`probe-search.json`).
  - The quiet-session card rests on "no tool calls", and the fixture's search index says
    otherwise. find-session-by-search ("planner") is not affected.
- **T36** `ui/app/e2e/scenarios.ts` quiet-session `truth` (the `measured-tools.diff` hunk at line
  176), and the report: a card's expectations are checked only as far as its truth reaches, and
  the report does not print them.
  - The truth checks only that the check row contains "Passed".
  - Expectation 1 ("reads as finished, not as broken or empty") has no check, and expectation 2's
    "says its verdict in words" passes while the words under it say the opposite (§ 2 items 2
    and 3).
  - Input: `raw/quiet-session-*.json`: `right: true` in 10 of 10.

## 4. Caveats to send with the round

- No people, no survey, no recordings of people, no paid level. Every run is a bot on synthetic
  fixtures, and a run's "recording" is its frames plus the bot log.
- The measured app is commit 374222d exactly. The header's "uncommitted changes" and its lists of
  app and tool files describe the worktree after the measure, not the measure (T32).
- A is R-05's last measure, unchanged. The only new runs are the 10 of the rotating card
  quiet-session.
- The trend row sums 7 scenarios, against R-05's 6: refused-call is fixed now. On R-05's set the row
  equals R-05 (24/24, 36/36, 21, 29, 1970). The rise to 29, 39 and 2343 is refused-call alone.
- refused-call has no baseline entry, so the ratchet fails until it is written. Its numbers follow
  the card's filter route, not the "1 refused" link.
- quiet-session completes in 10 of 10 runs and is clean. Its truth does not see that its target
  row's sentence contradicts the verdict, or that nothing says the session ended.
- The contract that measured this round has no rule for overlapping svg texts. The overlap at
  1024x768 on Read the logs counts as clean.
- `screen_only.steers` and `glance_cost.median` give no signal. `layout_shift` is cumulative.
- The R-06 trend row and its open counts 0/0/9 come from the first measure, before this round's
  reviews. The after-measure rewrites the row.

## 5. Decision

R-03-D1 (UXF-013). Target metric (`ux/rounds/R-04/decision.md`): `screen_only.actions` and
`glance_cost.p95` of failing-check@1280x720. The 20 B runs and the 20 A runs of B's scenarios are
identical to R-05's after-measure. My values, from `raw/`:

| step | A | B | separates? |
|---|---|---|---|
| 1 hard gates | agent-lane, failing-check: 8 of 8 gating runs complete and clean, 12 of 12 measured; keyboard pass | 8 of 8 complete and clean, 12 of 12 measured; keyboard pass (`keyboard.log`) | no |
| 2 open S1, S2 by `found_on` | 0, 0 | 0, 0 (the findings as before the reviews: open S3 only) | no |
| 3 ratchet, gating, light | failing-check@1280x720: actions 2, p95 2 | target better: actions 1, looks 2, p95 1. Worse beyond tolerance: agent-lane@1280x720 actions 2→3, looks 3→4, time_to_act max 1→2, p95 1→3, reading_load max 142→192, median 141→185.5; failing-check@1280x720 reading_load max 158→180, median 142→161. 1440x900 equal | trade-off |
| 4 survey | none | none | no signal |
| 5 reviewers | below | | |

Values the round states differently: none at the gating viewports. The decision table again leaves
out the measured-only viewports, where B does the same (`decision.out`):

- At 1024x768: failing-check on B gains actions 2→1, looks 3→2, p95 2→1 (reading_load max 154→172).
  Agent-lane on B loses actions 2→3, looks 3→4, time_to_act max 1→2, p95 1→3 (reading_load max
  144→184).
- At 390x844: agent-lane on B now costs a scroll that A no longer needs since UXF-019: actions 2→3,
  looks 3→4, p95 1→3. Failing-check on B goes p95 3→2, with actions and looks equal.

So B moves one scroll from failing-check to agent-lane at 1280x720 and 1024x768. At 390x844 it adds
one to agent-lane and saves none on failing-check's actions. The order gives no recommendation
before step 5. B makes more cells worse, so the default is A.

Why A:

- On A at 1280x720, the found check's name and "Found · 1 match" stand on the fold
  (`shots/decision-a-failing-check-1280x720.jpg`).
- On B, the lanes fall below the fold (`shots/decision-b-agent-lane-1280x720.jpg`).
- B adds 22 to 50 visible words beyond the tolerance on both scenarios.

R-05-D1 (UXF-030): no decision this round, because B is not built.

Decision: A, B wins one scroll on failing-check at 1280x720 and 1024x768, where A already shows "Found · 1 match" on the fold, but adds a scroll to agent-lane at 1280x720, 1024x768 and now 390x844 (actions 2 to 3, glance_cost.p95 1 to 3) and 22 to 50 words beyond tolerance, with both versions equal on gates and open S1/S2.
