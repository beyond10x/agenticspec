# R-05 review: report reviewer

Verdict: not fit to send as is. Every number in `report.md`, its decision table and the R-05 trend
row recomputes exactly from the 90 raw run files. What they say about the UI is wrong:

- The drop from 24/24 to 8/28 clean gating runs, and from 36/36 to 12/42 measured, comes from one
  contract rule added this round. The rule finds nothing a person can see (T27, § 1).
- A has not changed since R-04's last measure. Its 80 runs have the same metrics, logs, completion
  and moments as `ux/rounds/R-04/raw-after/`.
- Nothing in `report.md` or `trend.md` names the new rule. "What moved" lists 60 runs going from
  "clean yes" to "no" as if the UI had changed (T28).

The new rotating card, refused-call, does measure something real. At 390x844 the event log hides
its Agent column, so the refused row cannot say which agent asked (§ 2 item 1).

Default action: send the round with § 4 attached and with no re-run of the first measure. Before
the after-measure, either fix T27 or note that the change to `Timeline.vue` now in progress moves
the text only to satisfy T27. In triage, file § 2 items 1 and 2. Fix T29 (pass counts in the trend
row) and T31 (the ratchet and the rotating card) before the next trend row and the next gate run.
Decision R-03-D1: A (§ 5).

Sources:

- the 90 run files in `ux/rounds/R-05/raw/`, the same as `target/ux/measure/R-05/*.json` (`diff -rq`);
- the 546 frames in `target/ux/measure/R-05/shots/`;
- the round log `target/ux-r05/round-before.log` (91 passed, 4.2 min);
- the earlier measure `target/ux-r05/first-6/` (80 runs, made before the tool changes and without
  refused-call);
- `git diff` of the tool files and the adapter;
- `ux/rounds/R-04/` (report-after.md, round-after.json, raw-after/, review-report.md, triage.md,
  decision.md);
- `ux/rounds/trend.md`, `ux/baseline.json`, the seven scenario cards;
- `ux/findings/UXF-001.md` to `UXF-024.md` as they are now (all last written before the round).

The measured build is commit 7e9c076 with no change in `ui/app/src`. I checked this in
`target/ui/www/assets/index-a74gZw0j.js`: it has `y:"10"` on the axis title and none of the
work-in-progress code (`takeReturn`, `sameMinute`).

The scratch files are in `target/ux-r05/review-report/`:

- `recompute.sh` and its output `recompute.out` (jq);
- `rows-check.sh` (the report's run tables against raw/);
- `probe.spec.ts` with its outputs `probe*.json`: hermetic Playwright on the measured build, 4
  tests, 2.1 s;
- `gates.log`: `keyboard.spec.ts` in full, plus `gates.spec.ts` for the decision's scenarios in
  the dark theme (the light runs would write `target/ux/metrics`), 17 tests, 24 s.

I used `round.json` only for comparison. This round has no people, no survey, no operator notes,
no round README and no paid level.

## 1. Are the numbers right and meaningful?

Recomputed with jq from `raw/`:

| number in report.md | report | recomputed | differs |
|---|---|---|---|
| runs | 28 + 42 on A, 8 + 12 on B | 90 files: A 28 + 42, B 8 + 12 | no |
| A gating complete / clean | 28 / 8 of 28 | 28 / 8; no run has `completion.error` | no |
| A measured complete / clean | 40 / 12 of 42 | 40 / 12; the 2 that do not complete are refused-call 390x844 | no |
| run tables (82 rows): end glance, scrolls, right, distinct problems | as printed | the same 82 rows (`rows-check.sh`); the 8 gating B runs have no row, only a count | no |
| problems seen on A | 3 keys, in 50, 40 and 10 runs | the same 3 keys at the same places | no |
| problems seen on B | 2 keys, in 20 and 20 runs | the same | no |
| metric table, light theme, gating (14 rows x 9 keys) | as printed | the same 126 values; `round.json` `metrics` is equal | no |
| base cells | 22 "within", refused-call "no base" | the same; no cell is beyond the tolerance or better | no |
| R-04 column (against `R-04/round-after.json`) | no cell marked | no cell differs | no |
| decision table (gating, light) | 11 rows | the same 11 rows; 1440x900 equal on every key | no |
| trend R-05 | 6, 8/28, 12/42, 3, 21, 29, 1970, 0/0/5 | the same. Sums without refused-call; with it they would be 29, 39 and 2343 | no |

What each number means this round:

- **The whole drop in clean runs comes from the vertical half of the svg-text rule**
  (`ui/app/e2e/layout.ts:41-43`, new this round):
  - All 396 problems in the round come from that one rule, and the round has no problem of any
    other kind.
  - The rule fires on the timeline's cost chart: "Running cost", whose line box starts 2 px above
    the svg, and the cost total ("$0.55", "$0.38"), whose line box starts 3 px above. It fires on
    every run that opens a session.
  - Nothing is cut:
    - The svg has `overflow: visible` (`Timeline.vue:405`; computed value in `probe.out.json`).
    - The ink of "Running cost" begins 2 px inside the svg. The ink of "$0.55" begins exactly at
      the svg's top edge.
    - The 6x crops `crop-title.png` and `crop-cost.png`, from
      `target/ux/measure/R-05/shots/refused-call-1440x900-light-03.jpg`, show both texts whole.
  - Without the rule, A would be 28/28 clean at the gating viewports and 42/42 measured, and pass
    28/28 and 40/42.
  - The earlier measure `target/ux-r05/first-6/round.json` has the same 80 runs before the rule
    was added: 24/24 and 36/36 clean, with metrics equal to this measure.
- **A equals R-04's last measure.**
  - Each of the 80 runs that R-04 also had matches `ux/rounds/R-04/raw-after/` on metrics, bot
    log, completion and moments. The only difference is the vertical problems (`recompute.out`,
    the "shared" block).
  - So "What moved since R-04/round-after.json" is entirely the new rule plus the new card.
  - The +2 to +3.5 `reading_load` against the base in 22 cells is R-03's change set, already
    reported in R-04. The base still holds R-02's values.
- **The gate is red on the committed build.** `gates.spec.ts` now applies the same rule. On the
  measured build, all 8 of the decision's scenario runs, A and B (dark theme), fail on the same two
  lines (`gates.log`). So `task check:app` would be red on main, which has no change to the UI.
  Because `ratchet` depends on `gates` (`playwright.config.ts:21`), the ratchet would not run
  either (T23, still open).
- **The keyboard half of gate 5 runs on B now and passes:** 9 of 9, refused-call and both B runs
  included (`gates.log`). It runs at 1440x900 only, in the light theme.
- **refused-call (the rotating card, new):**
  - The bot needs 2 scrolls at every viewport, and 3 at 390x844.
  - After the Decisions filter, the refused row is out of view even at 1920x1080. This happens
    because the bot scrolls only until the filter chip shows at the bottom edge; the first row
    starts 51 px below the chips (`probe-refused-1440.json`). Its `glance_cost.p95` 3 and
    `time_to_act_steps.max` 2 come from the event log sitting at the bottom of a long page, read
    with the bot's minimum scroll.
  - The card's route includes a filter click that is not needed: the default "Key events" view
    already lists the refused row, third from the top (`crop-events-default.png`). So
    `screen_only.actions` 4 measures the card's route, not the shortest route.
  - The 2 runs that do not complete are a real defect (§ 2 item 1). The report says only "does
    not complete" (T30).
- **Trend comparability.** The sums now leave out refused-call (T21 fixed): 21, 29, 1970, the same
  as R-04. The pass counts do not leave it out: 8/28 and 12/42 include its 4 + 6 runs, so they
  cannot be compared with R-04's 24/24 and 36/36 even apart from T27 (T29).
- **No signal:**
  - `screen_only.steers` is 0 in all 90 runs.
  - `glance_cost.median` is 1 everywhere except refused-call at 390x844 (2).
  - Light and dark are equal on every metric of every A run. UXF-016's 390x844 difference from
    R-04 is gone, which shows that fix held.

Triage rule 4, R-04's change set (`ux/rounds/R-04/triage.md`) in R-05:

| change | target | R-05 | moved? |
|---|---|---|---|
| UXF-010 back link keeps the search | back-to-list right and clean | right 10 of 10; clean only because of T27 | held |
| UXF-016 heading stays still on a phone | nothing above the list moves at 390x844 | `layout_shift` equals R-04 after; light = dark | held |
| UXF-023 Agents table at 1024x768 | names on one line | runs equal R-04 after | held |
| UXF-018 and UXF-020 end label at its tick | no horizontal svg-text problem | 0 in 90 runs | held |
| UXF-013 decision R-03-D1 | A and B measured | measured again, identical values (§ 5) | unchanged |

## 2. Findings the report misses

1. **On a phone the event log hides the Agent column, so the refused decision does not say which
   agent asked.**
   - Under 720 px, `EventLog.vue` hides the Agent and Size cells (`hide-sm`).
   - At 390x844 the refused row reads "09:00:31 Decision Refuse · Classifier ·". Its Agent cell
     ("Sub-agent 1") has `display: none` and no title, and no other cell carries the agent
     (`probe-refused-390.json`; `target/ux/measure/R-05/shots/refused-call-390x844-light-06.jpg`).
   - The card's truth and its second expectation ("its row says which agent asked and what refused
     it") fail.
   - Seen on refused-call, 1 of 7 scenarios, at 1 of 5 viewports (390x844, measured only), in both
     themes: 2 of 90 runs.
   - No record covers it. UXF-011 dealt with cut cells and is closed.
2. **The session page's Agents table drops the refusal that the list shows.**
   - The list's Tool calls cell reads "3 · 1 refused"
     (`target/ux/measure/R-05/shots/refused-call-1440x900-light-00.jpg`).
   - On the session page, the Agents table shows Tool calls 2 and 1 with no refusal. The Checks
     card says "Refused then retried · Passed".
   - The only signs of the refusal on the page are the timeline's 10 px mark on Sub-agent 1's lane
     and a red row in the event log at the bottom of the page (`...-light-03.jpg`, `...-light-05.jpg`).
   - Seen on refused-call, at all 5 viewports, in both themes. It is copy, so no check sees it.

Not missed: UXF-019 (agent-lane at 390x844: glance 2, then a scroll of 46 px, unchanged), UXF-013
(failing-check at 1280x720: 1 scroll), UXF-022 and UXF-024 (tests red on the measured build,
`target/ux-r05/set-red.log`).

## 3. Tool defects

R-04's T20 to T26 and the R-03 defects still open, against the tools in the worktree:

| defect | status in R-05 | evidence |
|---|---|---|
| T4 what "pass" means in the trend | fixed | the `TREND_HEAD` sentence; see T29 for the counts |
| T5 vertical svg text | done, but wrongly | T27 |
| T6 steers never counted | not changed | 0 in 90 runs |
| T8 dirty check does not say what is dirty | not fixed | "with uncommitted changes in ui/ or ux/". Here only tools and the adapter were dirty; `ui/app/src` was at the commit |
| T11 contact sheet | not fixed | still completion frames of A only (`report.spec.ts:145`); 50 captions read "problems" because of T27 |
| T13 first glance only in the log | not fixed | |
| T16 changes not mapped to targets | not fixed | see T28 |
| T20 last round's file | fixed | compares with `R-04/round-after.json` |
| T21 trend sums | fixed for the sums | `report.spec.ts:305`; see T29 |
| T22 time zone | fixed | `playwright.config.ts:17` `timezoneId: 'UTC'`; ticks read 09:00:15 |
| T23 ratchet behind a red gate | partly | the findings rule now runs with the gates; the ratchet still depends on `gates` (`playwright.config.ts:21`), and the gates are red because of T27 |
| T24 choice of shots | partly | decision frames now at every gating viewport. The decision table still leaves out the measured-only viewports (§ 5). 5 of the 6 worst-moment slots show T27's 2 px line box |
| T25 `found_on` | partly | report.md prints it. UXF-019 and UXF-022 say `A` but show on B as well (agent-lane B at 390x844 also needs a scroll; B does not change the list). Both are S3, so step 2 is not affected |
| T26 run count in the comment | fixed | "90 runs (about 4.5 min)"; the round took 4.2 min against 540 s |

New:

- **T27** `ui/app/e2e/layout.ts:41-43`: the vertical svg-text check compares the text's
  `getBoundingClientRect()` with the svg's box at 1 px.
  - The text's rect is its line box: font ascent plus descent, about 15 px for 11 px text. That
    is taller than the ink.
  - The check does not look at whether the svg clips at all. The comment says "text above or
    below the svg is cut off as well", which is false when the svg has `overflow: visible`.
  - Its self-test (`gates.spec.ts:56-66`) covers only text entirely outside a 40 px svg, which is
    itself `overflow: visible`.
  - Input: the 396 problems in `raw/*.json`, line box 2 and 3 px above the svg. `probe.out.json`
    shows ink 2 px inside and 0 px, with `overflow: visible`.
  - Result: 20 of 28 gating runs and all B runs are counted as failing gate 1, and `task check:app`
    is red on main.
- **T28** `ui/app/e2e/report.spec.ts` (header and "What moved"): the report does not say which
  tool or scenario changes went into the measure.
  - 60 lines "clean yes to no, problems 0 to 2" stand as movements of the UI. The rule that caused
    them is named nowhere in report.md or trend.md.
  - Input: `target/ux-r05/first-6/round.json` (24/24, 36/36) against `round.json` (8/28, 12/42),
    with equal metrics.
- **T29** `ui/app/e2e/report.spec.ts:313-314`: the trend row's gating pass and measured pass count
  every A run, the rotating card's included, while the sums leave the card out.
  - The "summed scenarios" column (6) describes only the sums.
  - Input: `trend.md` R-05, 8/28 and 12/42 against R-04's 24/24 and 36/36. The 4 + 6 refused-call
    runs are in the counts.
- **T30** `ui/app/e2e/measure.spec.ts:79` and `scenarios.ts` `truth`: a truth returns only a
  boolean. A run that is "right no" records no reason: `completion.error` is null, and the report
  prints "the run does not complete" without saying which part failed.
  - Input: `raw/refused-call-390x844-light.json` `completion` `{seen: 1, right: false, error:
    null}`. The cause (the hidden Agent cell) was found only by a probe.
- **T31** `ui/app/e2e/ratchet.spec.ts:42,65,81-85,107`: the ratchet treats every adapter scenario
  as permanent, with no case for a rotating card.
  - refused-call has no baseline entry, so the ratchet fails on it ("not in the baseline") until it
    is written in.
  - Once it is written in, the "later round drops it" of `adapter.json` `rotating_about` fails
    against main ("dropped from the baseline").
  - Input: `ux/adapter.json` `rotating: ["refused-call"]`, and `ux/baseline.json` without
    refused-call.

## 4. Caveats to send with the round

- No people, no survey, no recordings of people, no paid level. Every run is a bot on synthetic
  fixtures, and a run's "recording" is its frames plus the bot log.
- A is R-04's last measure, unchanged: commit 7e9c076, with B behind `?layout=b`. The changes this
  round are in the tools and the adapter only.
- The whole drop to 8/28 and 12/42 clean comes from a new contract rule that counts a line box 2 to
  3 px above the cost chart's svg. The svg does not clip, and no pixel is cut. Without that rule, A
  is 28/28 and 42/42 clean.
- The gate on the committed build is red for the same reason, so the ratchet does not run.
- refused-call is a rotating card. It is left out of the trend's sums but included in its pass
  counts. Its 2 runs that do not complete (390x844) are a real defect: the phone event log hides
  the agent.
- refused-call's numbers measure the card's route (the Decisions filter) with the bot's minimum
  scroll. Its `glance_cost.p95` 3 comes from the event log sitting at the bottom of the page.
- `screen_only.steers` and `glance_cost.median` give no signal. `reading_load` depends on the
  viewport, and `layout_shift` is cumulative.
- The open counts 0/0/5 are from before this round's reviews.

## 5. Decision

R-03-D1 (UXF-013). Target metric (`ux/rounds/R-04/decision.md`): `screen_only.actions` and
`glance_cost.p95` of failing-check@1280x720. The 20 B runs, and the 20 A runs of B's scenarios,
match R-04's after-measure on metrics, logs and completion, so every value below is R-04's again.
My values, from `raw/`:

| step | A | B | separates? |
|---|---|---|---|
| 1 hard gates | agent-lane, failing-check: 8 of 8 gating runs complete, 0 of 8 clean, all on T27's line box; keyboard pass | 8 of 8 complete, 0 of 8 clean, the same two lines; keyboard pass (first time on B) | no: the same false problem on both |
| 2 open S1, S2 by `found_on` | 0, 0 | 0, 0 | no |
| 3 ratchet | failing-check@1280x720: actions 2, p95 2 | target better (1, 1). Worse beyond tolerance at agent-lane@1280x720: actions 2→3, looks 3→4, time_to_act max 1→2, glance_cost.p95 1→3, reading_load max 142→192, median 141→185.5. Also failing-check@1280x720: reading_load max 158→180, median 142→161. 1440x900 equal | trade-off |
| 4 survey | none | none | no signal |
| 5 reviewers | below | | |

Values the round states differently:

- Its "B at the gating viewports: 0 of 8 clean", read on its own, would end the order at step 1
  with A. A's runs of the same scenarios are 0 of 8 clean too, for the same false reason, so step 1
  does not separate.
- The decision table still leaves out the measured-only viewports. There B does the same:
  - at 1024x768, agent-lane on B: actions 2→3, looks 3→4, time_to_act max 1→2,
    glance_cost.p95 1→3, reading_load median 106→150;
  - at 1024x768, failing-check on B: actions 2→1, looks 3→2, glance_cost.p95 3→1;
  - at 390x844, glance_cost.p95 goes 2→3 on agent-lane and 3→2 on failing-check.

So B moves one scroll from failing-check to agent-lane, at 1280x720 and again at 1024x768. The
order gives no recommendation before step 5. B makes keys worse, so the default is A.

Why A: R-04's reasons hold, since the evidence has not changed.

- On A at 1280x720, the found check's name and "Found · 1 match" stand on the fold
  (`shots/decision-a-failing-check-1280x720.jpg`).
- On B, the timeline's lanes are below the fold (`shots/decision-b-agent-lane-1280x720.jpg`).
- B adds 22 to 50 visible words beyond the tolerance on both scenarios.

Decision: A, the values are R-04's unchanged: B wins one scroll on failing-check@1280x720 and 1024x768, where A already shows "Found · 1 match" on the fold, but adds that scroll to agent-lane (glance_cost.p95 1 to 3, actions 2 to 3) and 22 to 50 words beyond tolerance, and both versions fail step 1 alike only on T27's line box.
