# R-03 triage

## Caveats

- No people and no paid levels, as in R-01 and R-02. Confidence 2 means two sources agree: a gate
  or metric of the round, the heuristic review, the report review, of this round or, for a finding
  still open, of an earlier round.
- Cost is not estimated: every finding gets cost 1.
- Frequency is the share of the 5 scenarios a finding shows on, at any viewport. UXF-010 shows on
  none: no scenario goes back to the list, so its priority is 0 although it is the one open S2.
- The round itself is flat: 20 of 20 gating and 30 of 30 measured runs pass, no problem seen. The
  findings come from the two reviews, not from a gate.
- Report review § 2 items 1 and 6 are UXF-015 (filed by the heuristic review); item 2 is UXF-017,
  item 3 UXF-018, item 4 UXF-013, item 5 UXF-019 (filed here). The report reviewer's T17 to T19 and
  the unfixed T2, T5, T9, T13, T14, T16 are tool defects, not UI changes; they stay listed in
  review-report.md.
- The heuristic reviewer noted that closed UXF-007's record says the lane cost is drawn at 14 px
  while it is 12 px (its test asserts at least 12 px). Not filed: the same cost shows at 14 px in
  the Agents row.

## Did the last change sets move their metrics?

| change | finding | target | R-02 | R-03 | moved |
|---|---|---|---|---|---|
| 1 | UXF-007 | agent-lane right at 390x844 | false, 2 runs | true, 2 runs | yes |
| 2 | UXF-011 | cut cells at 390x844 | 6 runs | 0 | yes |
| 3 | UXF-009 | the labels of the test | old labels | new labels | yes; it caused the wrapped tile labels of UXF-015 |
| 4 | UXF-006 | Sessions 1 and the heading after "planner" | 3 | 1, "1 session matching" | yes, in the frames only (T19) |
| 5 | UXF-008 | aria-pressed after Space | not in the round | not in the round | held by the gate only |

From review-report.md § 1 (recomputed from the raw run files).

## Priorities

priority = severity weight x frequency x confidence / cost

| finding | severity | frequency | confidence | priority | in the set |
|---|---|---|---|---|---|
| UXF-015 trend marks without period or scale push labels onto two lines | S3 | 4/5 | 2 (R-03 heuristic and report reviews) | 1.6 | yes |
| UXF-012 a check's status is a bare count | S3 | 3/5 | 2 (R-02 and R-03 heuristic reviews) | 1.2 | yes |
| UXF-014 timeline mark details on hover only | S3 | 3/5 | 2 (R-02 and R-03 heuristic reviews) | 1.2 | yes |
| UXF-017 "Active" beside "Agent working time" | S3 | 3/5 | 1 | 0.6 | yes |
| UXF-013 failing check below the fold at 1280x720 | S3 | 1/5 | 2 (glance_cost.p95 2, both reviews) | 0.4 | yes, tie with UXF-016 and UXF-018 taken by the anchor card failing-check; a design decision (decision.md), waits |
| UXF-016 search box moves while typing on a phone | S3 | 1/5 | 2 (layout_shift 0.028, heuristic review) | 0.4 | no: the set is full |
| UXF-018 timeline end label past the card on the embed page | S3 | 1/5 | 2 (R-02 and R-03 report reviews) | 0.4 | no |
| UXF-019 lane partly in view on a phone | S3 | 1/5 | 1 | 0.2 | no |
| UXF-010 back to the list forgets the search | S2 | 0/5 | 2 (R-01 and R-03 heuristic reviews) | 0 | no; its change and test wait (test.fixme in findings.spec.ts) |

## Change set (5)

Each test in `ui/app/e2e/findings.spec.ts` ran red on the R-03 build (commit e67e964), then the
change made it green.

1. UXF-015: the tile's trend line stands beside the value, so the label keeps the tile's width and
   no value drops out of its row at 24 h; the line is an image named by its figure, step, period and
   scale, also as its tooltip. Target: no tile label on two lines and one row of values at 1440x900
   and 1280x720 with 24 h; every trend line named.
2. UXF-012: "Found · 1 match" and "Not certain · 1 possible match" in place of "Found · 1" and
   "Unknown · 1 (1 possible)". Target: the test's three status lines.
3. UXF-014: on a focused lane the arrow keys step from mark to mark and show the tooltip, with a
   cursor on the mark; Escape or leaving the lane hides it. Target: the tooltip by keyboard alone.
4. UXF-017: the Agents column "Active" is "Wall time", with a tooltip. Target: the test's header.
5. UXF-013: design decision R-03-D1 in decision.md (B: the Agents and Checks row above the timeline
   when a check found something). B is not built; the default is A.

## Build notes

- UXF-010's change (the back link keeps the list's search and slice) was written before this
  triage, then set aside when the formula left it out; the test stays `test.fixme`. It waits for a
  scenario that goes back to the list.
- The first build of UXF-014 stepped once and then stood still: the lanes are recomputed between
  key presses, so the mark is found again by its start time, not by its object.
- `task check:app` passes with the set; the ratchet holds with no key worse beyond its tolerance.

## Round numbers, before and after the set

| | gating pass | measured pass | distinct problems | actions | looks | reading load max (sum) | open S1/S2/S3 |
|---|---|---|---|---|---|---|---|
| before (report.md) | 20/20 | 30/30 | 0 | 13 | 21 | 1649 | 0/1/3 |
| after (report-after.md, the trend row) | 20/20 | 30/30 | 0 | 13 | 21 | 1664 | 0/1/4 |

Reading load rose by 3 words on each of the 6 session-page cells (agent-lane, failing-check,
embed-session at both gating viewports): "Wall time", "1 match", "possible match". Each is within
its 5 % tolerance, so the ratchet holds; the baseline is unchanged. Open S3: UXF-013 stays,
UXF-012 and UXF-014 closed, UXF-016, UXF-018 and UXF-019 filed and open (UXF-015 and UXF-017
filed and closed).
