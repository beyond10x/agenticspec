# R-04 triage

## Caveats

- No people and no paid levels, as in R-01 to R-03. Confidence 2 means two sources agree: a gate or
  metric of the round, the heuristic review, the report review, of this round or, for a finding
  still open, of an earlier round.
- Cost is not estimated: every finding gets cost 1.
- Frequency is the share of the 6 scenarios a finding shows on, at any viewport, on A. back-to-list
  is new this round; it goes back to the list, so UXF-010 has a frequency for the first time.
- The round tools changed before the measure (T2, T5, T9, T13, T14, T16 to T19; review-report.md
  § 3 judges each). Two of the changes made A look worse with no change to the UI: the new scenario
  (4 gating runs not right, UXF-010) and the svg text check of the contract (4 embed-session runs not
  clean, UXF-018). Without back-to-list the first measure's sums are R-03's: 13, 21, 1664.
- The trend's open counts of R-01 and R-02 were wrong (T9); they are now recomputed from the records'
  new `filed_in` and `closed_in` fields: R-01 0/3/2 (was 0/0/0), R-02 0/1/3 (was 0/3/2), R-03 0/1/4.
- Report review § 2 item 1 is UXF-020 (filed by the heuristic review); item 2 is UXF-024 (filed
  here); item 3 extends UXF-018 to 1920x1080 (noted in its record). Its T20 to T26: T20, T22, T23
  and T26 are fixed in this round's tools (see the build notes); T21, T24, T25 stay open.
- UXF-021 is found on B only. It is part of decision R-03-D1, not a change to A.

## Did the last change sets move their metrics?

| change | finding | target | R-03 before | R-04 | moved |
|---|---|---|---|---|---|
| 1 | UXF-015 | tile labels on one line at 24 h | two labels on two lines | one line (shots/slice-kpi-averages-1440x900-light-02.jpg) | yes, held |
| 2 | UXF-012 | the three status lines | "Found · 1", "Unknown · 1 (1 possible)" | "Found · 1 match", "Not certain · 1 possible match" | yes, held |
| 3 | UXF-014 | the tooltip by keyboard | mouse only | not in the round; findings.spec.ts green | held by the gate only |
| 4 | UXF-017 | the Agents header | "Active" | "Wall time" | yes, held |
| 5 | UXF-013 | decision R-03-D1 | B not built | A and B measured: decision.md | measured; the answer is open |

From review-report.md § 1 (rule 4 table). The R-03 set's reading-load rise (+3 words in 6 cells) is
within tolerance and the baseline holds R-02's values.

## Priorities

priority = severity weight x frequency x confidence / cost

| finding | severity | frequency | confidence | priority | in the set |
|---|---|---|---|---|---|
| UXF-010 back to the list forgets the search | S2 | 1/6 | 2 (gate 3 false_complete on 10 of 10 back-to-list runs; both reviews) | 1.0 | yes |
| UXF-016 the search box moves while typing on a phone | S3 | 2/6 (find-session-by-search, back-to-list at 390x844) | 2 (layout_shift 0.028; R-03 and R-04 heuristic reviews) | 0.67 | yes |
| UXF-023 the Agents table wraps names at 1024x768 | S3 | 2/6 (failing-check, agent-lane) | 1 | 0.33 | yes, see below |
| UXF-013 failing check below the fold at 1280x720 | S3 | 1/6 | 2 (glance_cost.p95 2; both reviews) | 0.33 | yes, a decision (decision.md), waits; ties go to the anchor card |
| UXF-018 embed timeline end label past the chart | S3 | 1/6 | 2 (gate 1, svg text check; report reviews R-02 to R-04) | 0.33 | yes, with UXF-020: one change, and it fails gate 1 |
| UXF-020 the same label on the session page of Fix the planner | S3 | 1/6 | 2 (gate 1; both reviews) | 0.33 | yes, with UXF-018 |
| UXF-019 lane partly in view on a phone | S3 | 1/6 | 2 (the report's scrolls column; R-03 report review) | 0.33 | no: the set is full |
| UXF-022 back on the list, focus starts at the top | S3 | 1/6 | 1 | 0.17 | no |
| UXF-024 a time range from a time to the same time | S3 | 1/6 | 1 | 0.17 | no |
| UXF-021 B's lanes below the fold | S3 | B only | 2 | (decision) | no: it is B's cost in decision.md |

UXF-023 (0.33) ties with UXF-013, UXF-018/020 and UXF-019. The anchor card's UXF-013 goes first
(rule 2); UXF-018/020 next, because it fails hard gate 1 and nothing lands until it is fixed. That
leaves one place for UXF-023 or UXF-019, neither on an anchor card: UXF-023, because it shows on 2
scenarios (8 runs) and UXF-019 on 1 (2 runs); its frequency above counts scenarios.

## Change set (5)

Each test in `ui/app/e2e/findings.spec.ts` ran red on the measured build (8 failed:
target/ux-r04/set-red.log), then the change made it green (24 of 24 finding tests).

1. UXF-010: the back link returns to the list address the session was opened from, with its search
   and slice (router.ts `backToList`). Target: back-to-list right and clean at every viewport;
   gate 3 green.
2. UXF-016: under 720 px the heading drops the words "at API list price" and keeps one line with and
   without a search. Target: nothing above the list moves at 390x844, at load or while typing.
3. UXF-023: from 901 to 1100 px the Agents table drops Tool calls and Peak context. Target: names on
   one line at 1024x768.
4. UXF-018 and UXF-020: a time label at the plot's right end ends at its tick. Target: no "svg text
   runs past its svg" in any run; gate 1 green on embed-session.
5. UXF-013: decision R-03-D1, A and B measured (decision.md); recommendation and default A; B
   stays behind `?layout=b`, not landed.

## Build notes

- Round tools fixed before the measure, each with a check that failed first: T18 and T17, T2, T13,
  T14, T16, T9 in `ui/app/e2e/round-lib.test.ts` (vitest; red on round.sh's `rm -rf
  target/ux/measure` and the old cell); the findings rule in `ui/app/e2e/records.spec.ts` (red on 7
  evidence paths under `target/` and on 19 records without `filed_in`); T19, the search truth now
  reads the heading and the tiles (red with the heading of the state before UXF-006); T5, the
  contract checks svg text (red on embed-session, UXF-018).
- R-03's raw run files and the frames the records cite are kept in `ux/rounds/R-03/raw/`; R-01 and
  R-02 records cite their round.json runs, since their raw files were overwritten.
- Fixed after the reviews, before the second measure: T20 (what moved compares with the last
  round's round-after.json), T22 (Playwright pins the time zone to UTC: the build node printed
  09:20:20, the local run 10:20:20), T23 (the findings rule runs with the gates, so a red gate does
  not hide it), T26 (the config comment's run count).
- The baseline takes the new scenario back-to-list at both gating viewports and keeps every older
  value (no key got lower beyond its tolerance, none higher).

## Round numbers, before and after the set

| | gating pass | measured pass | distinct problems | actions | looks | reading load max (sum) | open S1/S2/S3 |
|---|---|---|---|---|---|---|---|
| before (report.md) | 16/24 | 28/36 | 2 | 21 | 29 | 1970 | 0/1/4 |
| after (report-after.md, the trend row) | 24/24 | 36/36 | 0 | 21 | 29 | 1970 | 0/0/5 |

The sums of the first measure cover 6 scenarios (R-03: 5); without back-to-list they are R-03's
13, 21, 1664. The after column of open counts is at the end of R-04: UXF-010 closed (S2 0);
UXF-016, UXF-018, UXF-020, UXF-023 closed; UXF-013, UXF-019, UXF-021, UXF-022, UXF-024 open.
Moved by the set (report-after.md, What moved): back-to-list complete and clean in 10 of 10 runs;
embed-session clean in 6 of 6 runs that had the label problem; layout_shift.score of
find-session-by-search and back-to-list at 390x844 0.028 to 0.0121 (the rest is the list getting
shorter). Worse within tolerance: layout_shift.score of find-session-by-search and back-to-list at the
gating viewports +0.0004 (tolerance 0.01); the baseline keeps the lower value.

A first version of the UXF-016 change put the heading's cost on a line of its own. The second
measure showed it moved the box 20 px at load instead of while typing and pushed the list's row below
the fold at 390x844 (failing-check and agent-lane 1 scroll to 2). It was replaced by the version above
and the test now fails on any element above the list that moves; the numbers above are of the
replacement.
