# R-04 review: report reviewer

Verdict: fit to send. Every number in `report.md`, its decision table and the R-04 trend row
recomputes exactly from the 80 raw run files. Nothing in it claims something that did not happen.
But four things in it read worse or better than they are:

- The drop from 20/20 to 16/24 clean gating runs is caused by the tools and the new scenario, not
  by the UI. On every metric, bot log and completion, A equals R-03's last measure
  (`ux/rounds/R-03/round-after.json`). The 8 lost runs are 4 runs of the new back-to-list, which
  measures open UXF-010 for the first time, and 4 embed-session runs. In those, the new svg-text
  check sees UXF-018, which has been open and unchanged since R-03 (§ 1).
- The trend row is not comparable with R-03's. It sums a sixth scenario (T21).
- "What moved since R-03" repeats R-03's own change set (T20).
- The app gate cited for this round ran on other source and was red. The ratchet did not run (T23).

Default action: send the round with § 4 attached and without a re-run. In R-04's triage, file
§ 2 items 1 to 3. Take UXF-010 into the change set: it now fails 10 of 60 runs, and it holds
`task check:app` red (T23). Fix T20 to T24 before R-05. Decision R-03-D1: A (§ 5).

Sources:

- the 80 run files in `ux/rounds/R-04/raw/`, byte-identical to `target/ux/measure/R-04/*.json`
  (`diff -rq`);
- the frames in `target/ux/measure/R-04/shots/` (308 files, 22 of them full-page);
- the round log `target/ux-r04/round-before.log` (81 passed, 3.7 min);
- the app gate log `target/ux-r04/check-pre.log`;
- `git diff c48aed9` of the tool files;
- `ux/rounds/R-03/` (report.md, report-after.md, round.json, round-after.json, review-report.md,
  triage.md, decision.md);
- `ux/rounds/trend.md`, `ux/baseline.json`, `ux/adapter.json`, the six scenario cards;
- `ux/findings/UXF-001.md` to `UXF-019.md` as they were before the reviews.

`round.json` was used only for comparison. The scratch recomputation is
`target/ux-r04/review-recompute.sh` (jq, not committed), and its output is
`target/ux-r04/review-recompute.out`. This round has no people, no survey, no operator notes, no
round README and no paid level.

## 1. Are the numbers right and meaningful?

Recomputed with jq from `raw/`:

| number in report.md | report | recomputed | differs |
|---|---|---|---|
| runs | 24 + 36 on A, 8 + 12 on B | 80 files: A 24 + 36, B 8 + 12 | no |
| A gating complete / clean | 20 / 16 of 24 | 20 / 16; no run has `completion.error` | no |
| A measured complete / clean | 30 / 28 of 36 | 30 / 28 | no |
| table rows, A (60): end glance, scrolls, right, distinct problems | as printed | the same 60 rows | no |
| problems seen | 2 keys, in 10 and 6 runs | 2 keys, in 10 and 6 runs, at the same places | no |
| metric table, light theme, gating (12 rows x 9 keys) | as printed | the same 108 values | no |
| base cells, deltas, verdicts | 22 cells "within", back-to-list "no base" | the same; no cell beyond or better | no |
| R-03 column (vs `R-03/round.json`) | 10 cells | the same 10 cells | no |
| B gating / measured | 8 of 8 and 12 of 12 complete and clean | the same | no |
| decision table (gating, light) | 11 rows | the same 11 rows; 1440x900 equal on every key | no |
| trend R-04 | 16/24, 28/36, 2, 21, 29, 1970, 0/1/4 | the same; 0/1/4 from the records before the reviews | no |
| trend R-01 to R-03 open counts | 0/3/2, 0/1/3, 0/1/4 | the same, from `filed_in` and `closed_in` | no |

Whether each number means what its name says:

- **A has not changed since R-03's last measure.** Every metric, bot log and completion of the 50
  runs that R-03 also had equals `ux/rounds/R-03/round-after.json`. The one exception: the
  embed-session runs at 1920x1080, 1440x900 and 1280x720 now carry the new svg-text problem. The
  app diff since c48aed9 is only B (`SessionPage.vue` and `router.ts` behind `?layout=b`, inert on
  A). So the round measures R-03's change set again, plus three tool changes. The report says
  only "uncommitted changes in ui/ or ux/".
- **The 4 runs that are not complete** are back-to-list, a new scenario. All 10 of its runs end
  "right no" and show open UXF-010: the list comes back at 72 h with an empty search box and 3
  rows (`shots/back-to-list-1440x900-light-04.jpg`). The report never names UXF-010 beside them.
  They are not a regression.
- **The 8 runs that are not clean** are not a regression either:
  - 4 are embed-session (gating). The contract now checks svg text (T5 fixed) and sees UXF-018,
    open since R-03 with the same pixels.
  - 4 are back-to-list. They show the defect of § 2 item 1, on the session page that back-to-list
    opens on the way. "Problems seen" lists that defect under "back-to-list" without its moment,
    so it reads as a defect of the list.
- **The R-03 column and "What moved"** compare with `R-03/round.json`, the measure before R-03's
  change set. The +2 to +3 `reading_load` in 10 cells comes from R-03's own change set ("Wall
  time", "1 match", "possible match"). `R-03/report-after.md` already reported it (T20).
- **The base** is still R-02's values (`ux/baseline.json`). Each of the 22 cells that differs is
  within its 5 % tolerance, and the report now says so (T17 fixed). back-to-list has no base.
  `ratchet.spec.ts` fails on a missing value, but the ratchet did not run on this source (T23).
- **The trend sums** cover 6 scenarios, against R-03's 5: actions 21, looks 29 and reading load
  1970 include back-to-list's 8, 8 and 306. Without back-to-list they are 13, 21 and 1664, which
  equal R-03's row exactly (T21).
- **"end glance" and "scrolls"** now show what T13 hid. failing-check needs 1 scroll at
  1280x720, 1024x768 and 390x844. The first glance (2 at 1280x720, 3 at 1024x768 and 390x844) is
  only in the log. At 1280x720 the frame shows the found check's name and "Found · 1 match" on
  the fold, and only its description is cut
  (`target/ux/measure/R-04/shots/failing-check-1280x720-light-01.jpg`). So the bot needs the
  scroll to see the whole item; a person can read the verdict without it. This matters for § 5.
- **"clean"** covers gates 1, 2 and 5 (axe-core) in the docs-site form of gate 1. The keyboard
  half of gate 5 is outside the round. In `check-pre.log` it failed for back-to-list (UXF-010).
  It never runs on B, because `keyboard.spec.ts:61` loops over `adapter.scenarios` only.
  Gate 4 is not measured: no scenario contains a fix, and UXF-010's test is still `test.fixme`
  (1 skipped).
- **The app gate "before the round"** (`target/ux-r04/check-pre.log`, written at 04:29:28) is not
  on the round's source. `ui/app/e2e/layout.ts` changed at 04:29:40: the gate names the element
  `text`, the round `text.tick`. The gate ran on the build server, the round with
  `slot --local`, and the tick labels differ by one hour ("09:20:20" against "10:20:20", T22).
  That gate was red (9 failed: 4 embed-session, 4 back-to-list, 1 back-to-list by keyboard), and
  the 3 ratchet tests "did not run".
- **No signal:** `screen_only.steers` is 0 and `glance_cost.median` 1 in all 80 runs.
  `layout_shift` is cumulative. Light and dark differ only in `layout_shift` at 390x844 (0.028
  against 0.0278), on find-session-by-search and now back-to-list too. Both type into the search
  box: this is UXF-016, now on 2 of 6 scenarios. The report shows no 390x844 metric.
- **Comparability with R-03:** the same bot, the same five old cards, and find-session-by-search
  with a stricter truth (T19 fixed; still right in 10 of 10). The changes: one new scenario, one
  new contract rule, and B. No card rotates. back-to-list is the first scenario in four rounds
  that opens "Fix the planner", which is where § 2 items 1 and 2 come from.

Triage rule 4, R-03's change set (`ux/rounds/R-03/triage.md`) in R-04's frames:

| change | target | R-04 | moved? |
|---|---|---|---|
| UXF-015 trend line beside the value | tile labels on one line at 24 h | one line at 1440x900 (`shots/slice-kpi-averages-1440x900-light-02.jpg`) | yes, held |
| UXF-012 status in words | "Found · 1 match", "Not certain · 1 possible match" | both (`shots/decision-a-failing-check.jpg`) | yes, held |
| UXF-014 marks by keyboard | tooltip by arrow keys | not in the round; `findings.spec.ts` passed in `check-pre.log` | gate only |
| UXF-017 "Wall time" | Agents header | "Wall time" (`shots/decision-a-failing-check.jpg`) | yes, held |
| UXF-013 decision R-03-D1 | B built and measured | B built behind `?layout=b`, 20 runs | measured (§ 5) |

## 2. Findings the report misses

1. **Session page of "Fix the planner": the last tick of the timeline, "11:00:30", runs past its
   svg.**
   - At 390x844 it runs 31 px past the svg (347..391 of 30..360) and is cut at the screen edge
     (`target/ux/measure/R-04/shots/back-to-list-390x844-light-02-full.jpg`).
   - At 1024x768, 1280x720, 1440x900 and 1920x1080 it runs 3 px past, and the card padding hides
     it (`target/ux/measure/R-04/shots/back-to-list-1440x900-light-02.jpg`).
   - Seen on back-to-list, 1 of 6 scenarios (the only one that opens this session), at 5 of 5
     viewports (gating 1440x900 and 1280x720), in both themes, at the moment "after the row of
     Fix the planner".
   - The report files it under back-to-list and gives no page. UXF-018 covers the embed page only.
     The R-03 review's "the session page's own axis ends well inside its card" was true only for
     "Port the store".
2. **"Nov 20, 11:00 – 11:00 · 31 s wall".**
   - The header of a 31-second session prints its span in minutes, so the span reads as a range
     from a time to the same time (`target/ux/measure/R-04/shots/back-to-list-1440x900-light-02.jpg`,
     `...-390x844-light-02-full.jpg`).
   - Seen on back-to-list, 1 of 6 scenarios, at all 5 viewports, in both themes. It is copy, so
     no check sees it.
3. **UXF-018 also reaches the card border at 1920x1080.**
   - On the embed page, "10:20:20" runs 14 px past its svg at 1920x1080 (1855..1898 of 36..1884)
     and ends on the card border (`target/ux/measure/R-04/shots/embed-session-1920x1080-light-00.jpg`).
   - At 1440x900 it runs 21 px past, and at 1280x720 24 px past. The record names only 1440x900
     ("reaches") and 1280x720.
   - Seen on embed-session, 1 of 6 scenarios, at 3 of 5 viewports (2 gating), in both themes.
     This extends UXF-018; it is not a new record.

Not missed: UXF-010 on back-to-list (the "right no" in 10 runs), UXF-016 (`layout_shift` 0.028
on back-to-list at 390x844 too), UXF-019 (agent-lane at 390x844, glance 2, then a scroll of
46 px, unchanged).

## 3. Tool defects

R-03's T1 to T19, against the tools in the worktree (`git diff c48aed9`):

| R-03 defect | status in R-04 | evidence |
|---|---|---|
| T1 Levels line | fixed | the report names where L1, L7 and the keyboard gate run |
| T2 problem key = rule + first node | fixed | `round-lib.ts:37-41`, tested at `round-lib.test.ts:38`. Exercised: 22 svg-text problems at different positions fold into 2 keys. The key holds the tick text, which depends on the time zone (T22) |
| T3 problems column summed | fixed (R-02) | |
| T4 completion and problems merged | partly fixed | the report and the contact-sheet captions keep them apart. `trend.md` "gating pass" is still both at once (`report.spec.ts:302`, `ok`), and the trend does not say so: 16/24 has a different cause than the report's "16 of 24 clean" |
| T5 contract skips svg descendants | fixed for horizontal svg text | `layout.ts:31-41`. It found UXF-018 and § 2 item 1. Vertical overflow and other svg shapes are still not checked |
| T6 steers never counted | documented, not changed | `adapter.json` `metric_notes`; still a ratchet key at 0 |
| T7 slice truth | fixed (R-02) | |
| T8 dirty check | fixed | it does not say what is dirty: here B only |
| T9 open counts before the reviews; old rows stale | fixed | `round-lib.ts:68-76` recomputes every row from `filed_in` and `closed_in` (values from `target/ux-r04/fix-records.sh`; checked against the records). R-04's own row is from before the reviews until the next write |
| T10 settle before start | fixed (R-02) | |
| T11 contact sheet | not fixed | still "completion frames" only (`report.spec.ts:126,145`), and it has no B frames |
| T12 cumulative layout_shift | documented, not changed | |
| T13 end glance hides the scroll | fixed | "end glance" and "scrolls" columns (`report.spec.ts:172-174`). The first glance (2 or 3) is still only in the log |
| T14 worst-moment shot without the problem's element | fixed | a full-page shot at a moment with a problem (`measure.spec.ts:59-63`); `shots/embed-session-1440x900-dark-00-full.jpg`. See T24 for the choice of moments |
| T15 base origin | fixed | the cells name the baseline file, the delta and the verdict |
| T16 no "did the last change set move" | partly fixed | "What moved" exists (`report.spec.ts:197-207`), but against the wrong measure, and it mixes causes (T20). It does not map changes to their targets |
| T17 base without tolerance | fixed | `round-lib.ts:23-34`: "(base 194, +3 within 9.7)" |
| T18 round.sh deletes earlier raw files | fixed for run files | `ux/round.sh:19` removes only `target/ux/measure/<tag>`, and the run files are copied to `raw/`. Frames are kept only in `target/` (git-ignored, `.gitignore:1`), apart from the 23 in `shots/` |
| T19 find-session-by-search truth = rows only | fixed | `scenarios.ts:94-107` and the card's `heading` and `tiles`. Red first: `target/ux-r04/t19-red.log` |

New:

- **T20** `ui/app/e2e/report.spec.ts:153-155`: the last round's file is always `round.json`.
  R-03 also has `round-after.json`, its last measure, which `trend.md` uses. So "What moved since
  R-03" and the R-03 column list 10 `reading_load` cells that belong to R-03's change set. They
  were already in `ux/rounds/R-03/report-after.md`, and A equals `round-after.json` in all of
  them. The 6 embed-session lines "clean yes to no" come from the new contract rule, not from the
  UI, and the section does not say so. Input: `ux/rounds/R-03/round-after.json` against
  `raw/*.json` (`target/ux-r04/review-recompute.out`, the last two blocks).
- **T21** `ui/app/e2e/report.spec.ts:300-302`: the trend sums actions, looks and reading load over
  whatever scenarios the adapter names, and the row does not record the scenario set. Input: R-04
  21, 29 and 1970 against R-03 13, 21 and 1664. back-to-list adds exactly 8, 8 and 306, and the
  five old scenarios are unchanged.
- **T22** `ui/app/playwright.config.ts`: no `timezoneId` and no `locale`, so the clock texts of
  the fixtures follow the host. `check-pre.log` (build server) reads "09:20:20" and "10:00:30".
  The round (`slot --local`) reads "10:20:20" and "11:00:30" in `raw/embed-session-1440x900-light.json`
  and `raw/back-to-list-1440x900-light.json`. Problem keys, frames and label widths depend on
  where the job ran, so the local gate and the forge can disagree.
- **T23** `ui/app/playwright.config.ts:18` (`ratchet` depends on `gates`) together with a scenario
  whose truth is an open finding. back-to-list fails the gates until UXF-010 is fixed, so
  `task check:app` stays red and the ratchet project, with the findings rule and the
  baseline-on-main check, never runs. Input: `target/ux-r04/check-pre.log`, "9 failed, 1 skipped,
  3 did not run". The same log is also not on the round's source (`layout.ts` was changed 12 s
  later), so this round has no gate run that matches it.
- **T24** `ui/app/e2e/report.spec.ts:127-133,238-245`, the choice of shots.
  - Worst moments: 5 of the 6 slots go to back-to-list's completion frame at five viewports (one
    defect, UXF-010). Its second defect (§ 2 item 1, the only one clipped on screen at 390x844)
    has full-page frames, but none was copied.
  - The decision frames are taken at the first gating viewport, 1440x900, where A and B are equal
    on every key. The viewport where they differ, 1280x720, has no frame in the round dir.
  - The decision table leaves out B's differences at 1024x768 and 390x844 (agent-lane
    `glance_cost.p95` 1 to 3 and 2 to 3; failing-check 3 to 1 and 3 to 2).
- **T25** `ux/findings/*.md` `found_on`, with SKILL.md § 3.4 step 2. Every record filed before
  the decision says `found_on: A`, by rule, including UXF-010. UXF-010 is on the list page and
  the back link, which B does not change (`router.ts` `layoutB` only reorders two blocks of
  `SessionPage.vue`). Counted literally, B has fewer open S2 and wins step 2 on a defect it
  shares. Neither the findings rule nor the report shows `found_on`, so nobody notices.
- **T26** `ui/app/playwright.config.ts:7-9`: the comment still says "a round measures 50 runs".
  It measures 80 runs in 3.7 min (`round-before.log`) against a 540 s global timeout. Each new
  scenario or decision variant adds 10 runs, with no warning before the timeout.

## 4. Caveats to send with the round

- No people, no survey, no recordings of people, no paid level. Every run is a bot on synthetic
  fixtures, and a run's "recording" is its frames plus the bot log.
- A is R-03's last measure, unchanged: commit c48aed9, plus B behind `?layout=b`.
- All of the drop from 20/20 to 16/24 clean gating runs is new scenario and new check:
  - back-to-list measures open UXF-010 (10 runs not right);
  - the svg-text rule sees open UXF-018 (embed-session) and a new defect on the session page of
    "Fix the planner" (§ 2 item 1).
- The trend row's sums include the new scenario. Without it they equal R-03's.
- "What moved since R-03" is R-03's own change set (+3 words) plus the new rule.
- The app gate log cited for the round ran on other source and was red (9 failed). The ratchet
  did not run. The keyboard gate never ran on B.
- Tick labels depend on the host's time zone: the build server and the local run differ by one
  hour.
- B is compared on one fixture session ("Port the store"), the only one with a found check. Both
  of B's scenarios open it.
- No signal from `screen_only.steers` or `glance_cost.median`. `reading_load` depends on the
  viewport, and `layout_shift` is cumulative.
- R-04's open counts (0/1/4) are from before this round's reviews. The trend recomputes them at
  the next write.

## 5. Decision

R-03-D1 (UXF-013). Target metric (`ux/rounds/R-03/decision.md`): `screen_only.actions` and
`glance_cost.p95` of failing-check@1280x720. My values, from `raw/`:

| step | A | B | separates? |
|---|---|---|---|
| 1 hard gates | A's gate fails are back-to-list and embed-session, outside the decision | 8 of 8 gating runs complete and clean (L2, L3); "on B" 8 of 8 passed in `check-pre.log`; keyboard not run on B | no |
| 2 open S1, S2 by `found_on` | 0, 1 (UXF-010) | 0, 0 literally; 0, 1 once UXF-010 counts for both (T25) | no, on the shared surface |
| 3 ratchet | failing-check@1280x720: actions 2, p95 2 | B better on the target (1, 1). B worse beyond tolerance on agent-lane@1280x720: actions 2 to 3, looks 3 to 4, time_to_act max 1 to 2, glance_cost.p95 1 to 3, reading_load max 142 to 192 (+50, tolerance 6.95), median 141 to 185.5. Also on failing-check@1280x720: reading_load max 158 to 180 (+22, tolerance 7.75), median 142 to 161 (+19, tolerance 6.95). 1440x900 equal on every key | trade-off |
| 4 survey | none | none | no signal |
| 5 reviewers | below | | |

Values that differ from the round's: none in its table. It leaves out step 2. It also leaves out
the measured-only viewports, where B does the same thing:

- at 1024x768, agent-lane on B goes from 0 scrolls to 1 (glance 3), and failing-check on B from
  1 scroll to 0;
- at 390x844, both scenarios need 1 scroll on both versions, and B moves agent-lane's first
  glance from 2 to 3 and failing-check's from 3 to 2.

So B moves one scroll from failing-check to agent-lane, at 1280x720 and at 1024x768. The order
gives no recommendation before step 5. B makes keys worse, so the default is A.

Why A. The two scenarios lose different things:

- On A at 1280x720, the found check's name and "Found · 1 match" stand on the fold (glance 2), and
  only the description is cut (`target/ux/measure/R-04/shots/failing-check-1280x720-light-01.jpg`).
- On B, the whole timeline below its legend, lanes and lane names included, is out of view
  (glance 3, `target/ux/measure/R-04/shots/agent-lane+B-1280x720-light-01.jpg`).
- B also adds 22 to 50 visible words on both scenarios at 1280x720.

Decision: A, B wins one scroll on failing-check@1280x720 where A already shows the check's name and "Found · 1 match" on the fold, but pushes agent-lane's whole timeline out of view (glance_cost.p95 1 to 3, actions 2 to 3) and adds 22 to 50 words beyond tolerance on both scenarios.
