# R-05 triage

## Caveats

- No people and no paid levels, as in R-01 to R-04. Confidence 2 means two sources agree: a gate or
  metric of the round, the heuristic review, the report review, of this round or, for a finding
  still open, of an earlier round.
- Cost: the heuristic reviewer's S, M or L where it gave one (UXF-025 to UXF-031); 1 (S) for the
  older records, which carry none.
- Frequency is the share of the 7 scenarios a finding shows on, at any viewport, on A.
- New this round: the rotating card `refused-call` (adapter `rotating`), gated and measured, left
  out of the trend's sums and pass counts and out of the ratchet. A first measure without it is
  kept in `target/ux-r05/first-6/` (24/24, 36/36, 0, 21, 29, 1970: R-04's row exactly).
- The round tools changed before the measure: the trend's head and summed set (T4, T21), the vertical
  half of T5, the keyboard gate on B, found_on in the report (T25), decision frames at every gating
  viewport (T24, its decision half). The vertical svg-text rule flagged every session view (396
  problems) for 2 to 3 px of line box with the glyphs inside the svg: both reviews call it harmless,
  the report review files it as T27. So the first measure's 8/24 and 12/36 are a tool defect, not
  the UI; A is R-04's last measure on every metric, log and completion (review-report.md § 1).
- Report review § 2 item 1 is UXF-025 (filed by the heuristic review); item 2 is filed here as
  UXF-032. Its T27 to T31: T27, T28, T29 and T31 are fixed in this round (build notes); T30 stays
  open.
- Decision R-03-D1 (UXF-013) is not answered; R-04's default A stands and B stays behind
  `?layout=b` (decision.md, second part).

## Did the last change sets move their metrics?

| change | finding | target | R-04 | R-05 (first measure) | moved |
|---|---|---|---|---|---|
| 1 | UXF-010 | back-to-list right at every viewport | 10 of 10 after | 10 of 10 | yes, held |
| 2 | UXF-016 | nothing above the list moves at 390x844 | layout_shift 0.0121 | 0.0121 | yes, held |
| 3 | UXF-023 | Agents names on one line at 1024x768 | one line | one line; findings.spec green | yes, held |
| 4 | UXF-018, UXF-020 | no time label past the chart across | 0 horizontal svg-text problems | 0 | yes, held |
| 5 | UXF-013 | decision R-03-D1 | A and B measured | unchanged values, answer open | waits |

## Priorities

priority = severity weight x frequency x confidence / cost

| finding | sev | frequency | confidence | cost | priority | in the set |
|---|---|---|---|---|---|---|
| UXF-031 sixth tile alone on a row at 1024x768 | S3 | 5/7 (every session view) | 2 (failing-check needs a scroll at 1024x768; heuristic review) | S | 1.43 | yes |
| UXF-025 phone event log hides the agent | S2 | 1/7 | 2 (refused-call not right at 390x844; both reviews) | M | 0.43 | yes |
| UXF-030 three answers under 14 px | S3 | 3/7 (agent-lane, failing-check, refused-call) | 1 | S | 0.43 | yes, a decision (R-05-D1), B left out |
| UXF-019 phone lane partly in view | S3 | 1/7 | 2 (scroll in the run; R-03 report review) | S | 0.29 | yes |
| UXF-026 "1 refused" leads nowhere | S3 | 1/7 | 2 (2 scrolls in every refused-call run; heuristic review and report review § 2 item 2) | S | 0.29 | yes |
| UXF-022 focus lost after going back | S3 | 1/7 | 1 | S | 0.14 | no: the set is full |
| UXF-024 a time range to the same minute | S3 | 1/7 | 1 | S | 0.14 | no |
| UXF-027 embed tick labels overlap | S3 | 1/7 | 1 | S | 0.14 | no |
| UXF-028 filter radios ignore the arrows | S3 | 1/7 | 1 | S | 0.14 | no |
| UXF-029 event log columns move per filter | S3 | 1/7 | 1 | S | 0.14 | no |
| UXF-032 Agents table drops the refusal | S3 | 1/7 | 1 | S | 0.14 | no |
| UXF-021 B's lanes below the fold | S3 | B only | 2 | | (decision) | no: B's cost in R-03-D1 |

No S1. UXF-030 and UXF-025 tie at 0.43; neither is on an anchor card, both are in. UXF-030 is a
layout choice with two reasonable versions (the dashboard's type scale against 14 px for three
answers), so it is decision R-05-D1 with B left out (decision.md). UXF-022 and UXF-024 were built
and run red before the reviews; with the formula's set they wait for the next round (their tests
and changes are kept in `target/ux-r05/next/`).

## Change set (5)

Each test ran red on the measured build (`target/ux-r05/set-red.log`: 5 failed), then green after
the change (`task check:app`, 79 of 79).

1. UXF-031: the tiles of a session stand in six equal columns, three from 960 px down, two under
   720 px. Asset: findings.spec.ts UXF-031 at 1024x768, 900x900 and 1280x720. Target: one row at
   1024x768; failing-check@1024x768 first glance 3 to 2.
2. UXF-025: under 720 px each event row names its agent under the event. Asset: findings.spec.ts
   UXF-025. Target: refused-call right at 390x844.
3. UXF-030: decision R-05-D1, B not built; recommendation and default A.
4. UXF-019: under 720 px the cost stands beside the title and the meta line under both; the note
   "at API list price" is dropped as on the list. Asset: findings.spec.ts UXF-019. Target:
   agent-lane@390x844 actions 3 to 2, glance_cost.p95 2 to 1.
5. UXF-026: the note "1 refused" is a button that shows the decisions of the event log, scrolls it
   into view with the refused row and moves the keyboard to the Decisions filter. Asset:
   findings.spec.ts UXF-026. Target: none in the ratchet (the card's act keeps the filter path).

## Build notes

- Tools fixed before the first measure, each held by a test: T4 and T21 (round-lib.test.ts, the
  trend's head and its summed set; red on HEAD's trend.md), the vertical half of T5 (gates.spec.ts,
  the contract's own test), the keyboard gate on B (keyboard.spec.ts, 2 more tests), T25 (the
  report's findings list shows found_on), T24's decision half (decision frames at every gating
  viewport).
- Fixed after the reviews, before the second measure: T27 (the vertical check takes the top one
  font size above the line box's bottom; the contract's own test has the case at y 10, the
  timeline title's line box), T28 (the report names the uncommitted files of the app apart from
  those of the tools and cards), T29 (the trend's pass counts and distinct problems cover the
  summed set too), T31 (the ratchet leaves the rotating card out).
- Gate time: `task check:app` Playwright 79 tests in 46 s; slowest test 3.7 s.
- The baseline is unchanged: the change set moves only measured-only viewports and the rotating
  card, and no gating value moved beyond its tolerance.

## Round numbers, before and after the set

| | summed scenarios | gating pass | measured pass | distinct problems | actions | looks | reading load max (sum) | open S1/S2/S3 |
|---|---|---|---|---|---|---|---|---|
| before (report.md, on the summed set) | 6 | 8/24 | 12/36 | 3 | 21 | 29 | 1970 | 0/0/5 |
| after (report-after.md, the trend row) | 6 | 24/24 | 36/36 | 0 | 21 | 29 | 1970 | 0/0/9 |

With the rotating card: gating 8/28 to 28/28 (complete 28/28 both), measured 12/42 to 42/42
(complete 40/42 to 42/42). The before column's 8/24 and 12/36 are T27 alone. Moved by the set
(report-after.md, What moved): refused-call@390x844 complete no to yes (UXF-025); agent-lane@390x844
1 scroll to 0, actions 3 to 2, glance_cost.p95 2 to 1 (UXF-019); failing-check@1024x768 first glance
3 to 2, scroll 140 px to 40 px, glance_cost.p95 3 to 2, still 1 scroll (UXF-031). The open S3 count
rises from 5 to 9: 7 records filed by the heuristic review and 1 here, 4 closed.
