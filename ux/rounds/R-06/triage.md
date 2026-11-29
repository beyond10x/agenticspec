# R-06 triage

## Caveats

- No people and no paid levels, as in R-01 to R-05. Confidence 2 means two sources agree: a gate or
  metric of the round, the heuristic review, the report review, of this round or, for a finding
  still open, of an earlier round.
- Frequency is the share of the 8 scenarios of the round a finding shows on, at any viewport, on A.
  Cost: the reviewer's S, M or L; S for the older records, which carry none.
- Cards: refused-call is a fixed card from this round (in the trend's sums and the ratchet; its
  baseline entries are written in this change). The new rotating card is quiet-session (a session
  with no tool calls; `ux/scenarios/quiet-session/`), gated, measured, left out of the sums.
- The first measure is commit 374222d with no change in `ui/app/src` (both reviews checked the
  bundle). Its header lists app files: those are this round's edits made after the build (T32,
  fixed: the round now records the state before its build). Its trend row went from 21, 29, 1970 to
  29, 39, 2343 only because refused-call joined the summed set (T33, fixed: the report and the trend
  now say so). On R-05's six scenarios every shared run is identical to R-05's after-measure.
- The report review's § 2 item 1 (labels overlap on Read the logs at 1024 px) is UXF-027 seen on a
  second card, added to that record; item 2 is UXF-033 (filed by the heuristic review); item 3 is
  UXF-034 (the same, its found_by now names both reviews). No new record from the report review.
- Decisions R-03-D1 and R-05-D1 are unanswered: default A for both (decision.md).

## Did the last change sets move their metrics?

| change | finding | target | R-05 after | R-06 first measure | moved |
|---|---|---|---|---|---|
| 1 | UXF-031 | six tiles in full rows at 1024x768 | one row | one row; findings.spec green | yes, held |
| 2 | UXF-025 | refused-call right at 390x844 | yes | yes | yes, held |
| 3 | UXF-030 | decision R-05-D1 | B not built | B not built | waits |
| 4 | UXF-019 | agent-lane@390x844 actions 2, p95 1 | 2, 1 | 2, 1 | yes, held |
| 5 | UXF-026 | none in the ratchet | test green | test green | held |

## Priorities

priority = severity weight x frequency x confidence / cost

| finding | sev | frequency | confidence | cost | priority | in the set |
|---|---|---|---|---|---|---|
| UXF-033 a passed check reads as if its condition happened | S2 | 5/8 (quiet-session, failing-check, agent-lane, refused-call, embed-session) | 2 (both reviews) | S | 3.75 | yes |
| UXF-032 Agents table drops the refusal | S3 | 3/8 (the Agents table of Port the store in failing-check, agent-lane, refused-call) | 2 (R-05 report review; R-06 heuristic review) | S | 0.75 | yes |
| UXF-024 a time range to the same minute | S3 | 2/8 (back-to-list, quiet-session) | 2 (R-04; both reviews of R-06) | S | 0.50 | yes |
| UXF-027 timeline labels print over each other | S3 | 2/8 (embed-session, quiet-session) | 2 (R-05; both reviews of R-06) | S | 0.50 | yes |
| UXF-022 focus lost after going back | S3 | 1/8 | 2 (R-04; R-06 heuristic review probe) | S | 0.25 | yes (tie, see below) |
| UXF-034 a one-turn session reads as unfinished | S3 | 1/8 | 2 (both reviews) | S | 0.25 | no |
| UXF-028 filter radios ignore the arrows | S3 | 1/8 | 2 (R-05; R-06 probe) | S | 0.25 | no |
| UXF-029 event log columns move per filter | S3 | 1/8 | 2 (R-05; R-06 probe) | S | 0.25 | no |
| UXF-013, UXF-021 | S3 | decision | | | | R-03-D1, default A |
| UXF-030 | S3 | decision | | | | R-05-D1, B not built |

No S1. UXF-033 is the only S2. Four findings tie at 0.25 for the fifth place and none is on an
anchor card; UXF-022 takes it because its change and its red test were rebuilt first from R-05's
record. UXF-028 and UXF-029 have failing tests written (red on the measured build,
`target/ux-r06/set-red2.log`); they are kept out of the suite in `target/ux-r06/next/` for the next
round.

## Change set (5)

Each test ran red on the measured build (`target/ux-r06/set-red.log`, `set-red3.log`, and with
`UX_WWW=target/ux-r06/www-before` for the later ones), then green after the change
(`task check:app`, Playwright 96 of 96 in 57.5 s).

1. UXF-033 (S2): the line under a passed check reads "Looks for: <condition>"; beside "Found" the
   statement stays (true there). Asset: findings.spec.ts UXF-033 (Read the logs, Port the store).
   A first version prefixed every check: the ratchet failed on reading load beyond tolerance at
   five cells, so the prefix is on passed checks only.
2. UXF-032: the Agents table prints "· 1 refused" beside the agent's tool calls (from the lane's
   refusals); on the chosen row it takes the row's ink colour (the red missed 4.5:1 on the dark
   wash, caught by UXF-003's test and the dark gates). Asset: findings.spec.ts UXF-032.
3. UXF-024: one time when both ends fall in the same minute (`format.ts` timeSpan). Assets:
   findings.spec.ts UXF-024, format.test.ts.
4. UXF-027: time labels measured in the axis font (canvas; 6.7 px a character only without one) and
   a label that would print over the one before it left out, the end-anchored last one kept
   (`timeline.ts` placeTicks). The layout contract gains a rule for two svg texts printed over each
   other (glyph height, not line box). Assets: findings.spec.ts UXF-027 (four pages, 960 to
   1920 px), gates.spec.ts contract test, timeline.test.ts.
5. UXF-022: back on the list (link or browser Back), the list focuses the row of the session left.
   Asset: findings.spec.ts UXF-022 (both ways).

## Round tools

Fixed, each held by a test (round-lib.test.ts or gates.spec.ts):

- T6: without a guidance cue `screen_only.steers` is left out of the metrics, the ratchet and the
  baseline (`round-lib.ts` unmeasured; the ratchet does not count the dropped key as worse).
- T11: the contact sheets show every moment at 1440x900; the completion sheet is kept beside them.
- T24, worst-moment half: one slot per defect and per run group (`pickWorst`).
- T30: a run that is not right records what its target read and which truth value it lacked
  (`whyNot`), in the run file, the report and the gate message.
- The label width estimate: the timeline measures its labels (change 4).
- The findings rule checks `found_on` (A, B or both); the rule moved into `round-lib.ts`
  recordProblems.
- T32 (round state before the build), T33 (summed set named, its change noted in the report and
  under the trend), T34 ("(no base)" says rotating or "the ratchet fails").
- Found in this round: `UX_RATCHET=write` rewrote every value, so a value within its tolerance
  raised the baseline (the first write took reading load 139 to 142 on eight cells). It now keeps
  an entry whose value is within its tolerance; the baseline is main's plus refused-call, minus
  steers.
- `harness.ts` reads `UX_WWW`, so a review probes the round's kept build while the next one is built.

Left open: T12 (cumulative layout_shift, kept with the adapter's written reason: a per-minute value
means nothing on a compressed clock), T35 (fixture search names), T36 (a card's expectations beyond
its truth), the decision table's measured-only viewports.

## Round numbers, before and after the set

| | summed scenarios | gating pass | measured pass | distinct problems | actions | looks | reading load max (sum) | open S1/S2/S3 |
|---|---|---|---|---|---|---|---|---|
| before (report.md, summed set of 7) | 7 | 28/28 | 42/42 | 0 | 29 | 39 | 2343 | 0/1/10 (after the reviews) |
| after (report-after.md, the trend row) | 7 | 28/28 | 42/42 | 0 | 29 | 39 | 2371 | 0/0/6 |

With quiet-session: gating 32/32 and measured 48/48 before and after. The after-measure runs the
new overlap rule, which the before-measure did not; it finds nothing after the change. On the
measured build the overlap is shown by the UXF-027 tests (red), not by a measure with the rule. Reading load rises 28 words over the summed
set ("Looks for:" on passed checks, "· 1 refused"), within its tolerance on every cell; the baseline
keeps main's values.
