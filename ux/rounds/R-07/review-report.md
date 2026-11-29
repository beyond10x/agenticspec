# R-07 review: report reviewer

Verdict: not fit to send as is. Every number in `report.md`, `round.json` and the R-07 trend row
recomputes exactly from the 90 run files in `raw/`. The app did not change: each of the 80 runs
shared with `R-06/round-after.json` is identical on metrics, bot log, scrolls, problems and
completion, except the 10 quiet-session completions. Those 10 moved because the card changed, not the
app. Three statements mislead:

- The 4 gating and 6 measured runs that fail are all quiet-session. They fail on the card's new
  truth ("Turn end"), which reads the event log. The report's error text blames the check row, which
  was never meant to hold "Turn end" (T37).
- "What moved" lists the 10 runs as "complete yes to no" with no word that only their card changed.
  The trend row's 28/32 and 42/48 read as an app regression (T38).
- The header says "App at commit de16166 with uncommitted changes", and `round.json` says
  `de16166+dirty`. The one app file it names, `ui/app/src/testing/fixtures.test.ts`, is a unit test
  and is not in the build (T39).

Default action: send the round with § 4 attached. Do not re-run the measure. In triage, treat the
quiet-session failure as UXF-034 (open, S3), not as a new defect. File § 2 items 1 and 2. Before the
after-measure, fix T37 and T38. Do not write quiet-session into the baseline before UXF-034's change
set is measured. No decision this round (§ 5).

Sources:

- the 90 run files in `ux/rounds/R-07/raw/`, recomputed with jq and a node one-off (not kept);
- `round.json` and `report.md`, for comparison only;
- `ux/rounds/R-06/` (round-after.json, report-after.md, triage.md, review-report.md, decision.md);
- `ux/rounds/trend.md`, `ux/baseline.json`, `ux/adapter.json` and the nine scenario cards;
- the app and the fixtures at commit de16166 (`git show`);
- the round tools: `ui/app/e2e/measure.spec.ts`, `report.spec.ts`, `scenarios.ts` and `ux/round.sh` as
  in the worktree (not changed after the measure), and `bot.ts` at HEAD (the measured version);
- the first measure of R-07 (not kept in the repository): same app, the old adapter (7 summed,
  quiet-session rotating, B included).

This round has no people, no survey, no operator notes, no round README and no paid level.

## 1. Are the numbers right and meaningful?

| number in report.md | report | recomputed from raw/ | differs |
|---|---|---|---|
| runs | 36 gating + 54 measured, A only | 90 files, variant A only, 9 scenarios x 5 viewports x 2 themes | no |
| gating complete / clean | 32 of 36 / 36 of 36 | 32 / 36; the 4 that fail are quiet-session | no |
| measured complete / clean | 48 of 54 / 54 of 54 | 48 / 54; the 6 that fail are quiet-session | no |
| run tables (90 rows): end glance, scrolls, right | as printed | the same 90 rows | no |
| problems seen | none | 0 problems at every moment of 90 runs | no |
| metric table (18 rows x 8 keys, light, gating) | as printed | equal on all 144 cells; equal to R-06 after-measure on the 16 shared rows | no |
| baseline verdicts | all "within" or equal | the same; back-to-list@1280x720 `reading_load.median` 123 against 123.5 is the only cell below its base, inside the tolerance | no |
| What moved | 10 quiet-session yes to no, 10 sub-agent-tools new, 20 B runs gone | the same | no |
| trend R-07 | 8, 28/32, 42/48, 0, 31, 43, 2659, 0/0/6 | the same; on R-06's 7 scenarios: 28/28, 42/42, 29, 39, 2371, equal to R-06 | no |
| card expectations | 18 of 19 checked | 16 fully, 2 in part, 1 none (T40) | yes, by 2 |

What each number means this round:

- **The app is R-06's after-measure, unchanged.** All 80 runs shared with `R-06/round-after.json`
  match, and so do all 16 shared metric rows. The first measure of R-07 (not kept in the repository)
  matches this one on all 80 runs both measures share, except the 10 quiet-session completions. The fix for
  UXF-034 that now sits uncommitted in `EventLog.vue`, `Timeline.vue` and `ui/fixtures/` was not in
  the build. Quiet-session's log still ends at the prompt, which is the measured app's behaviour
  (`EventLog.vue` at de16166: Key events show the notable events only, and in `ui/fixtures/events.json`
  the model turn and the turn end of `ses-demo-0003` have `notable: false`).
- **Gating 32 of 36 and the trend's 28/32 are the new truth reading UXF-034.**
  - The quiet-session card now asks that the event log's top row (newest first) holds "Turn end".
  - On the measured app that row is "Prompt · by human", so all 10 runs are "right: no".
  - On the old card the same app completed 10 of 10 (the first measure of R-07, and R-06).
  - So the drop is a card change that exposes UXF-034, an open S3. It is not a regression of the app.
  - Gate 3 now fails on an S3 until UXF-034's change set lands.
- **The quiet-session truth covers half of UXF-034.** It reads the event log's top row only. The
  other half of the finding, the lane that draws no agent work, has no check. That row is not in view
  at 1440x900 either (the Events card starts at the fold, `shots/quiet-session-1440x900-light-02.jpg`).
  A fix that makes the turn end notable turns the run green while the lane can stay empty.
- **quiet-session is a fixed card without a baseline.** The ratchet fails until it is written. The
  report says so ("no base: the ratchet fails until it is written"). Its metrics (actions 1, looks 2,
  reading load 146 and 142) come from runs that are not right. A baseline written now holds the route
  on the screen before UXF-034's fix.
- **sub-agent-tools (the new rotating card) measures the event log's place on the page.**
  - At every viewport it takes 2 scrolls, and 3 at 390x844. At 1920x1080 it still takes 2.
  - The second scroll is 91 to 92 px at 1920 to 1024 px, the same as in refused-call. The bot scrolls
    the Tool calls chip to 24 px above the fold (`bot.ts` `reach`), so the one row under it is out of
    view. A person scrolling to read the log would not pay it.
  - So actions 5, `glance_cost.p95` 3 and `time_to_act_steps.max` 2 come from the card's long route
    and the bot's minimum scroll (the same shape as refused-call, R-05 review § 1).
  - The card is right in 10 of 10 runs, and its truth checks what its two expectations say.
- **The reading-load headroom is almost gone.** It is +8 of 9.7 on agent-lane@1440x900 and +8 of 9.65
  on failing-check@1440x900, because the baseline keeps main's values from before R-06's change set.
  Two more words on the session page fail the ratchet on these cells.
- **No signal:**
  - `glance_cost.median` is 1 in every gating run.
  - Light and dark are equal on every metric of every run.
  - `layout_shift.score` is cumulative (T12). After this measure `bot.ts` replaced it with
    `layout_shift.max_window`, so the after-measure's key is not comparable with this one.
- **Not exercised:** the decision table's new rows for the measured-only viewports. The adapter has
  no decision and there are no B runs, so that code did not run this round.

## 2. Findings the report misses

1. **A sub-agent's one tool call shows in the Tool calls view as an ordinary call, though it was
   refused and never ran.**
   - With Sub-agent 1 chosen and Tool calls pressed, the only row reads "09:00:31 · Sub-agent 1 ·
     Shell · Bash · 48 B · ·" (`shots/sub-agent-tools-1440x900-light-06.jpg` and `-dark-06.jpg`).
   - Nothing on the row marks the refusal. It shows elsewhere: in the Agents row ("1 · 1 refused"),
     as a mark on the lane, and behind the Decisions chip.
   - Fixtures: `ses-demo-0001.13` (`tool_call` Bash) is followed by `ses-demo-0001.14` (`decision`
     Classifier, Refuse), with no tool result.
   - The card's user asks which tools the agent called, and reads "Bash" as a call that ran.
   - Seen in sub-agent-tools, 10 of 10 runs, every viewport and theme. The truth looks only for
     "Bash" and the agent, so the run is right.
2. **With an agent chosen, the rest of the session page still counts the whole session, and no word
   says so.**
   - With Sub-agent 1 chosen, the event log, the lane and the Agents row narrow to it.
   - The tiles, Checks, Cost by model and Prompts by author do not narrow.
     - The tiles read "Tool calls 3, 1 refused" and "Human prompts 2"
       (`shots/agent-lane-1440x900-light-03.jpg`).
     - Prompts by author reads "Human 2, Parent agent 1", while Sub-agent 1 had one prompt, from its
       parent (`shots/sub-agent-tools-1440x900-light-06.jpg`).
   - The cards sit on the user's way from the lane down to the log.
   - Seen in sub-agent-tools and agent-lane, every run.

Not missed but mislabelled: the quiet-session failure is UXF-034, still open. The report states the
failure ("Worst moments") with the wrong element and does not tie it to UXF-034 (T37).

Not missed:

- UXF-013: failing-check at 1280x720 still takes 1 scroll (closed as decided A).
- UXF-034: the event log of Read the logs still ends at the prompt.

## 3. Tool defects

Status against the measured tools:

| defect | status in R-07 | evidence |
|---|---|---|
| T11 contact sheet, legibility | reopened | `report.spec.ts` `sheet`: the columns follow the longest run. Its 7 moments (sub-agent-tools) shrink every frame to about 240 px wide inside a 360 px box that is about 60 % grey. The words cannot be read (`shots/contact-light.jpg`, `contact-dark.jpg`) |
| T12 cumulative `layout_shift` | measured cumulative; replaced after the measure | raw files carry `layout_shift.score`; the worktree's `bot.ts` and adapter name `layout_shift.max_window` |
| T30 / `whyNot` | runs, wrong for a truth beyond its target | T37 |
| T32 state before the build | holds | the header lists no file of the later UXF-034 edits; runs equal R-06 after |
| T33 summed set named | holds for the set | "+ quiet-session" in the report and under the trend. Not for a changed truth (T38) |
| T34 "(no base)" wording | holds | quiet-session: "the ratchet fails until it is written"; sub-agent-tools: "rotating card, not ratcheted" |
| T35 fixture search names | open in the measured build | `ui/fixtures/sessions.json` at de16166, the same `names` tail on all three sessions. Edited in the worktree after the measure |
| T36 expectations printed | done, with T40 | report § "Card expectations" |

New:

- **T37** `ui/app/e2e/scenarios.ts` `whyNot`, with `measure.spec.ts`: it tests every string of the
  card's truth against the target's text. A truth value read from another element is named as
  missing from the target.
  - Input: `raw/quiet-session-*.json`, `completion.error` "the target reads "✓ Waiting on human Passed
    …", without "Turn end"". The target is the check row, and the truth reads "Turn end" from the
    event log's top row (`scenarios.ts` quiet-session `truth`).
  - The run file does not record what that row read. The report's Worst moments and the gate message
    point the reader at the wrong card.
  - The function's own comment says a truth that reads more than the target names no missing value.
- **T38** `ui/app/e2e/report.spec.ts` "What moved" (`round-lib.ts` `moved`) and the trend note: a
  run whose card changed is listed like a run the app moved.
  - Input: 10 lines "run quiet-session …: complete yes to no". `ux/scenarios/quiet-session/scenario.json`
    is in the header's changed list, and all 80 other shared runs are identical.
  - The trend note names the set change only. A truth change inside a fixed card moves the pass counts
    with no note.
- **T39** `ui/app/e2e/report.spec.ts` (`app = changed.filter(p => p.startsWith('ui/app/src/'))`, and
  `dirty`): a unit test under `ui/app/src` counts as a change of the app.
  - Input: the header "App at commit de16166 with uncommitted changes" and `round.json` `commit`
    `de16166+dirty`, with only `ui/app/src/testing/fixtures.test.ts` listed. The first measure of
    R-07 (not kept in the repository) on the same build says `de16166`.
  - `ui/fixtures/` goes into the "tools, cards and adapter" list, though the app shows it.
- **T40** `ui/app/e2e/report.spec.ts` (`unchecked` counts only `none`) with `scenarios.ts` `CHECKS`:
  "18 of 19 expectations are checked" counts a partial check as a check.
  - Input: agent-lane "truth, in part: …".
  - Quiet-session's first expectation ("still reads as finished, not as broken or empty") is listed as
    checked. Its check reads one row of the event log and nothing of the lane (§ 1), and it does not
    say "in part".

## 4. Caveats to send with the round

- No people, no survey, no paid level. Every run is the screen-only bot on synthetic fixtures, and a
  run's recording is its frames plus the bot log.
- The measured app is commit de16166, the same as R-06's after-measure. The "uncommitted changes" in
  the header are one unit test (T39).
- The 4 gating and 6 measured runs that do not complete are quiet-session, under its new truth. They
  show UXF-034 (open, S3), not a regression. The error text names the wrong element (T37).
- The trend row sums 8 scenarios, against 7 in R-06. On R-06's set it equals R-06. The fall to 28/32
  and 42/48 is quiet-session's new truth alone (T38).
- quiet-session has no baseline, so the ratchet fails until it is written. Write it after UXF-034's
  change set is measured.
- The quiet-session truth checks the event log half of UXF-034 only.
- sub-agent-tools' 2 scrolls at 1920 to 1024 px include one of about 91 px that the bot's minimum
  scroll causes.
- Reading-load headroom is 2 words on agent-lane@1440x900 and failing-check@1440x900.
- `layout_shift` here is cumulative. The tools now measure `layout_shift.max_window`, so the
  after-measure is not comparable on that key.
- The open counts 0/0/6 were read when the report was written. The records now close UXF-013,
  UXF-021 and UXF-030 in R-07 (decisions answered A), so a rewritten row reads 0/0/3.
- The contact sheets cannot be read at their size (T11).

## 5. Decision

No decision this round. `ux/adapter.json` names no decision. R-03-D1 and R-05-D1 were answered A, and
`raw/` holds A runs only, so there is no B to compare.
