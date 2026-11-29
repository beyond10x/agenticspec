# R-07 triage

## Caveats

- No people and no paid levels, as in R-01 to R-06. Confidence 2 means two sources agree: a gate or
  metric of the round, the heuristic review, the report review, of this round or, for a finding
  still open, of an earlier round.
- Frequency is the share of the 9 scenarios of the round a finding shows on, at any viewport, on A.
  Cost: the reviewer's S, M or L.
- Cards: quiet-session is a fixed card from this round (in the trend's sums and the ratchet; its
  baseline entries are written in this change). The new rotating card is sub-agent-tools (focus
  Sub-agent 1, show its tool calls; `ux/scenarios/sub-agent-tools/`), gated, measured, left out of
  the sums. The summed set is 8 scenarios, against R-06's 7.
- The round was measured twice before the change set, both on the app of de16166 unchanged. The
  first measure ran the R-06 adapter (7 summed, quiet-session rotating, B included): 28/28, 42/42,
  0 problems, 29 actions, 39 looks, reading load 2371, every run equal to R-06's after-measure. It is
  not kept in the repository. The second, `report.md`, ran the new cards and the R-07 tools
  before the build: the quiet-session truth reads the card's first expectation (T36), so its 10 runs
  are "not right" on the measured app. That is UXF-034, not a regression (report review § 2, T37).
- Decisions R-03-D1 and R-05-D1 were answered A (owner, 2026-11-29): UXF-013, UXF-021 and UXF-030
  are closed as decided A with their decision id, and B (`?layout=b`) is removed (decision.md).

## Did the last change sets move their metrics?

| change | finding | target | R-06 after | R-07 first measure | moved |
|---|---|---|---|---|---|
| 1 | UXF-033 | "Looks for:" on passed checks | yes | yes; findings.spec green | yes, held |
| 2 | UXF-032 | Agents table "· 1 refused" | yes | yes | yes, held |
| 3 | UXF-024 | one time for one minute | yes | yes | yes, held |
| 4 | UXF-027 | no overlapping axis labels | 0 problems | 0 problems | yes, held |
| 5 | UXF-022 | focus back on the row | test green | test green | held |

## Priorities

priority = severity weight x frequency x confidence / cost

| finding | sev | frequency | confidence | cost | priority | in the set |
|---|---|---|---|---|---|---|
| UXF-029 event log columns move per filter | S3 | 2/9 (refused-call, sub-agent-tools) | 2 (R-05; R-07 heuristic review) | S | 0.44 | yes |
| UXF-028 filter radios ignore the arrows | S3 | 2/9 (refused-call, sub-agent-tools by keyboard) | 2 (R-05; R-06 probe; R-07 heuristic review) | S | 0.44 | yes |
| UXF-034 a one-turn session reads as unfinished | S3 | 1/9 | 2 (both R-07 reviews; the quiet-session gate) | S | 0.22 | yes |
| UXF-035 a refused tool call reads as one that ran | S3 | 1/9 | 2 (both R-07 reviews) | S | 0.22 | yes |
| UXF-036 cards count the whole session with an agent chosen | S3 | 2/9 (agent-lane, sub-agent-tools) | 1 (R-07 report review) | M | 0.11 | yes, as decision R-07-D1 (B not built, default A) |

No S1 and no S2. Five findings, five changes; UXF-036 is a design choice with two versions
(decision.md), so it waits for the answer and blocks nothing.

## Change set (5)

Each asset ran red on the measured build (de16166, built from git into `target/ux-r07/main`, run
with `UX_WWW`), then green after the change (`task check:app`).

1. UXF-029: above 720 px the event log has a fixed table layout, a set width for every column but
   What. Asset: findings.spec.ts UXF-029 (1280x720, 1024x768, 1920x1080, six filters each).
2. UXF-028: the filters are a roving radio group (one Tab stop; arrows, Home, End). The keyboard
   gate reaches a filter by Tab and the arrows. Asset: findings.spec.ts UXF-028.
3. UXF-034: a context wash narrower than 6 px is widened; Key events end with the last turn end.
   Assets: findings.spec.ts UXF-034, and the quiet-session truth (T36).
4. UXF-035: a tool call a decision refused reads "<tool> · refused" in the refusal colour. Asset:
   findings.spec.ts UXF-035.
5. UXF-036: decision R-07-D1, B not built.

Decisions answered: UXF-013 (asset findings.spec.ts UXF-013 now holds A with and without the old
parameter), UXF-021, UXF-030 closed as decided A.

## Round tools

Fixed, each held by a test:

- T12: `layout_shift.score` (cumulative, page load included) is replaced by
  `layout_shift.max_window`, the worst window of the run: the load up to the first action, then each
  action or scroll (`bot.ts` cut). The ratchet skips the retired key against main once its successor
  is in the baseline (`round-lib.ts` RETIRED); the baseline takes the new key in this change.
- T35: the fixtures' search names are each session's project, title, models and tools, as the
  store builds them (`ui/fixtures/sessions.json` and the channel scripts; `src/testing/fixtures.test.ts`,
  red on the old fixtures).
- T36: every card expectation names what checks it (`scenarios.ts` CHECKS, `records.spec.ts`); the
  report prints them; the quiet-session truth reads the turn end. T40 (R-07 report review): a check
  "in part" is counted apart (`round-lib.ts` coverage).
- The decision table lists every viewport, the measured-only ones marked (`round-lib.ts`
  decisionRows, round-lib.test.ts).
- The e2e suite is type-checked by the gate (`e2e/tsconfig.json`, `npx tsc --noEmit -p
  e2e/tsconfig.json` in `scripts/check-app.sh`; round-lib.test.ts holds the line).
- T39 (R-07 report review): only the bundle's sources count as the app; unit tests and the
  fixtures module are tools, `ui/fixtures` is listed apart (`round-lib.ts` splitChanged).

Left open: T37 (`whyNot` names a truth value as missing from the target when the truth reads it
elsewhere), T38 ("What moved" does not say a run moved because its card changed), T11 reopened
(contact sheet frames too small to read), refused-call's first expectation (checked by nothing).

## Round numbers, before and after the set

| | summed scenarios | gating pass | measured pass | distinct problems | actions | looks | reading load max (sum) | open S1/S2/S3 |
|---|---|---|---|---|---|---|---|---|
| first measure (R-06 adapter, not kept) | 7 | 28/28 | 42/42 | 0 | 29 | 39 | 2371 | 0/0/6 |
| before (report.md) | 8 | 28/32 | 42/48 | 0 | 31 | 43 | 2659 | 0/0/6 (after the reviews: 0/0/8) |
| after (report-after.md, the trend row) | 8 | 32/32 | 48/48 | 0 | 31 | 43 | 2659 | 0/0/1 |

With sub-agent-tools: gating 32/36 and measured 48/54 before, 36/36 and 54/54 after. The only metric
that moved is sub-agent-tools@1280x720 reading load max, 160 to 162 (the rotating card, not
ratcheted). The baseline takes quiet-session (now fixed) and `layout_shift.max_window` in place of
`layout_shift.score` (T12); every other value is main's.
