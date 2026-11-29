# R-03 review: report reviewer

Verdict: fit to send. Every number in `report.md` and the R-03 trend row recomputes exactly from the
50 raw run files. Nothing in it claims something that did not happen. Five things in it carry less
than they seem to:

- 11 metric cells read worse than the base, and all 11 are within tolerance (§ 1, T17).
- The completion column reads "glance 1" in 50 of 50 rows, but failing-check still needs a scroll
  at 1280x720 (T13).
- The report cannot show that R-02's change set moved its targets (T16).
- A clean contract does not cover three visible defects (§ 2).
- The raw files that older finding records cite have been overwritten (T18).

Default action: send the round with § 4 attached and without a re-run. In R-03's triage, file § 2
items 1 to 3. Fix T13, T16, T17 and T18 before R-04.

Sources: `target/ux/measure/<scenario>-<WxH>-<theme>.json` (50 files, written by the measure project
of `ux/round.sh` for this round), `target/ux/measure/shots/*.jpg` (158 frames),
`target/ux-r03/round-before.log` (the round command's log: 51 passed, 2.2 min),
`target/ux-r03/check-app-before.log` (the app gate, `task check:app`, on the same commit right after
the round), the tool source (`ui/app/e2e/*.ts`, `ui/app/playwright.config.ts`, `ux/round.sh`),
`ux/adapter.json`, `ux/scenarios/*/scenario.json`, `ux/baseline.json`, `ux/findings/` (UXF-001 to
UXF-014), `ux/rounds/R-02/` (report, round.json, review-report.md, triage.md, shots) and
`ux/rounds/trend.md`. `round.json` was used only for comparison. The measure was not re-run. This
round has no people, no survey, no operator notes, no round README and no paid level. The scratch
recomputation is `target/ux-r03/recompute.sh` (jq, not committed).

## 1. Are the numbers right and meaningful?

Recomputed with `jq` from the raw files:

| number in report.md | report | recomputed | differs |
|---|---|---|---|
| runs | 20 gating + 30 measured | 50 files, 20 + 30 | no |
| gating runs complete / clean | 20 of 20 / 20 of 20 | 20 / 20 | no |
| measured runs complete / clean | 30 of 30 / 30 of 30 | 30 / 30; no run has `completion.error` | no |
| table rows: completion, right, distinct problems (50 rows) | as printed | the same 50 rows | no |
| problems seen | none | 0 distinct problem strings over all moments | no |
| metric table, light theme, gating (10 rows x 9 keys) | as printed | the same 90 values | no |
| `(base …)` cells | as printed | equal to `ux/baseline.json`; 11 cells differ from the run, all within tolerance (below) | no, but see T17 |
| R-02 column | 11 cells | the same 11 cells differ from `ux/rounds/R-02/round.json`; the other 79 are equal | no |
| trend R-03: gating pass, measured pass, distinct problems | 20/20, 30/30, 0 | 20/20, 30/30, 0 | no |
| trend R-03: actions, looks, reading load max (sums) | 13, 21, 1649 | 13, 21, 1649 (R-02: 1634; +15 = five cells of +3) | no |
| trend R-03: open S1/S2/S3 | 0/1/3 | 0/1/3 (UXF-010 S2; UXF-012, 013, 014 S3) when written | no, but see T9 |
| `round.json` metrics and runs (completion, problems, log) | | equal to the raw files after sorting | no |

The 11 cells that differ from the base and from R-02 are all `reading_load` and all higher:

| scenario@viewport | key | base (= R-02) | R-03 | tolerance |
|---|---|---|---|---|
| agent-lane@1280x720 | max | 139 | 142 | 6.95 |
| failing-check@1440x900 | median | 166 | 167.5 | 8.3 |
| failing-check@1280x720 | median | 139 | 142 | 6.95 |
| find-session-by-search@1440x900 | max / median | 139 / 120.5 | 142 / 124 | 6.95 / 6.03 |
| find-session-by-search@1280x720 | max / median | 139 / 120.5 | 142 / 124 | 6.95 / 6.03 |
| slice-kpi-averages@1440x900 | max / median | 139 / 139 | 142 / 142 | 6.95 / 6.95 |
| slice-kpi-averages@1280x720 | max / median | 139 / 139 | 142 / 142 | 6.95 / 6.95 |

The cause is R-02's UXF-009 change on the overview. Compared with `ux/rounds/R-02/shots/slice-kpi-averages-1440x900-light-02.jpg`:

- Four labels got longer: "Agent working time" +1, "Waiting on a human" +2, "Cache hit share" in
  the tile and in the column head +1 each, "at API list price" +1.
- One note got shorter: "$0.96 in total, at list price" became "$0.96 in total", −3.
- Net: +3 words.

Every overview look carries the +3, and so do the session-opening looks of agent-lane and
failing-check at 1280x720. The ratchet passes, so no key is worse beyond its tolerance:
`check-app-before.log` shows "the metrics hold the baseline" passed. R-02's build note "no key
worse" is true only in that sense.

Whether each number means what its name says:

- **The base is a real comparison this round.** `ux/baseline.json` holds R-02's values. It was not
  rewritten before this round. Its last commit predates the R-02 build, and no improvement was
  measured, so nothing had to be written. `main` now has a baseline, and "the baseline is no worse
  than on main" ran and passed, where in R-02 it was skipped. That closes R-02's T15 in effect.
  But a reader of the table sees "142 (base 139)" and cannot tell that this passes (T17).
- **The state measured** is commit e67e964, and the report says so. That is R-02's change set
  (commit 0d88ad4), plus a rename of the product from sessionspec to agenticspec (title, theme key,
  event names) and nothing else under `ui/app/src` or `ui/fixtures`. The rename does not change
  word counts. The dirty check excludes `ux/rounds`, and only `ux/rounds/trend.md` and
  `ux/rounds/R-03/` were changed when the report was written.
- **"20 of 20 runs are clean"** covers gates 1, 2 and 5 (axe-core). Gate 1 is still the docs-site
  form, with vertical page scroll allowed. The keyboard half of gate 5 is not in the round: it
  passed 5 of 5 in `check-app-before.log`, and the report does not say so. Gate 4, "every fix
  takes at most 2 actions", is not measured. No scenario contains a fix, and UXF-010's gate-4 test
  is skipped ("1 skipped" in `check-app-before.log`).
- **"completion: glance 1"** is again 50 of 50 (T13). The first looks in the bot logs:
  - failing-check `look the target: 2` at 1280x720, a gating viewport, then `scroll 51.65625`;
  - failing-check `3` at 1024x768 and 390x844;
  - agent-lane `look the lane of Sub-agent 1: 2` at 390x844, then `scroll 46.046875`.

  These are byte-identical to R-02. UXF-013 has not moved, and it was not in R-02's change set.
- **"distinct problems: 0"** and **measured 30/30** are true. In R-02, 6 runs had problems (two
  event-log cells cut at 390x844), and agent-lane at 390x844 was not right in 2 runs. Both moved
  (table below). Zero problems also means the problem key (T2), the worst-moment shot choice (T14)
  and the caption of a failing run go unexercised this round.
- **`screen_only.steers`** is 0 everywhere and **`glance_cost.median`** is 1 in all 50 runs: no
  signal. **`reading_load`** depends on the viewport, and its 5 % tolerance hides a +3-word rise
  (above). **`layout_shift.score`** is cumulative (T12). The light and dark metrics are equal in
  all 25 pairs except `layout_shift.score` at 390x844: agent-lane 0.0007 against 0.0013,
  find-session-by-search 0.028 against 0.0278. Both are measured only. 0.028 would be beyond the
  0.01 tolerance if that viewport were gated, and no earlier value exists to compare it with.
- **Comparability with R-02**: the same 5 scenarios, 5 viewports, 2 themes, bot, truths and metric
  code. Only `playwright.config.ts`'s reporter changed (the ten slowest tests). No card rotates, so
  the round itself can find nothing new (§ 4).

Triage rule 4, R-02's change set (`ux/rounds/R-02/triage.md`) against its targets:

| change | target | R-02 | R-03 | moved? |
|---|---|---|---|---|
| UXF-007 lane label keeps its cost on a narrow plot | agent-lane right at 390x844 | false in 2 runs | true in 2 runs; the lane reads "Sub-agent 1 $0.07" (`target/ux/measure/shots/agent-lane-390x844-light-04.jpg`) | yes |
| UXF-011 event log fits its card on a phone | no cut cell at 390x844 | 6 runs, 2 distinct problems | 0 | yes |
| UXF-009 one name per figure | the new labels | old labels (R-02 shot above) | new labels in every overview frame | yes; cost +3 words in 11 cells, and the wrapped labels of § 2 item 1 |
| UXF-006 figures follow the search | Sessions 1 and the heading after "planner" | heading counted 3 sessions (R-02 review § 1) | "1 session matching in the last 72 h · $0.38", Sessions 1 (`target/ux/measure/shots/find-session-by-search-1280x720-light-02.jpg`) | yes in the frames. No round number can see it: the scenario's truth checks only the rows |
| UXF-008 Space acts like Enter | aria-pressed after Space | not in the round | not in the round; no scenario presses Space. `findings.spec.ts` and the keyboard spec pass in `check-app-before.log` | not visible in the round |

4 of 5 moved where the round can see them, and the fifth is held by the gate only. The report shows
none of these movements directly (T16).

## 2. Findings the report misses

1. **Overview, 24 h slice: two tile labels wrap and push their values out of line.** Since UXF-009,
   "Agent working time" and "Waiting on a human" wrap to two lines beside the small trend mark. "38
   s" and "31%" then sit about 18 px below the other four values, so the row of figures no longer
   reads across (`target/ux/measure/shots/slice-kpi-averages-1440x900-light-02.jpg`,
   `...-1280x720-light-02.jpg`, `...-1920x1080-light-02.jpg`). In the default 72 h only the
   Sessions tile draws a trend mark and nothing wraps
   (`target/ux/measure/shots/find-session-by-search-1440x900-light-00.jpg`). It does not wrap at
   1024x768 either. Seen on slice-kpi-averages, 1 of 5 scenarios, at 1440x900 and 1280x720
   (gating) and 1920x1080, both themes. No check sees it, because nothing is cut and nothing
   overflows. R-02's triage made the wrap on purpose ("A tile label wraps instead of being cut
   off"), and nobody looked at the result.
2. **"Active 20 min" beside "Agent working time 1 min".** The Agents table's Active column is the
   span from the agent's first to last event (`ui/app/src/components/AgentTable.vue:42`), so the
   main agent reads 20 min, including the 19 min waiting on a human. The tile above it says "Agent
   working time 1 min, 6% of wall time". These are two durations of the same agent with no word
   that tells them apart (`target/ux/measure/shots/failing-check-1440x900-light-02.jpg`). Seen on
   agent-lane, failing-check and embed-session, 3 of 5 scenarios, at every viewport except 390x844,
   where the column is hidden (`hide-sm`), in both themes. UXF-009 covered one figure under two
   names, not two different figures that read as one.
3. **embed-session: the last time label of the timeline reaches, then crosses, the card border.**
   "10:20:20" ends on the card's right border at 1440x900 and runs over it at 1280x720
   (`target/ux/measure/shots/embed-session-1440x900-light-01.jpg`,
   `target/ux/measure/shots/embed-session-1280x720-light-01.jpg`, right end of the axis). This was
   R-02 review § 2 item 4 at 1440x900 and was not filed. It now shows at both gating viewports.
   embed-session only, 1 of 5 scenarios, both themes. No check sees text inside the svg (T5). The
   session page's own axis ends well inside its card.
4. **failing-check still needs a scroll at 1280x720 (UXF-013, open).** It is unchanged from R-02,
   with the same `scroll 51.65625`, and the target is out of view at 1024x768 and 390x844
   (`target/ux/measure/shots/failing-check-1280x720-light-01.jpg`). Seen on failing-check, an
   anchor, 1 of 5 scenarios, at 1280x720 (gating), 1024x768 and 390x844. The report hides it behind
   "glance 1" (T13).
5. **agent-lane at 390x844: the lane button is only partly in view after the session opens.** The
   log shows glance 2, then a scroll of 46 px, the same as R-02. 1 of 5 scenarios, 390x844, measured
   only. It costs one action, and the report does not show it (T13).
6. **The tile trend marks carry no period or scale.** In the 24 h slice, five of them are a stroke
   of a few pixels and a dot (`target/ux/measure/shots/slice-kpi-averages-1440x900-light-02.jpg`).
   R-01 and R-02's heuristic reviews named this under heuristic 5, and it was never filed. Seen on
   slice-kpi-averages, 1 of 5 scenarios, at all viewports. The Sessions tile mark shows on all
   overview scenarios.

## 3. Tool defects

Status of R-02's T1 to T16. Since R-02, none of the tool files changed except
`playwright.config.ts` (its reporter) and the rename in `harness.ts`.

| R-02 defect | status in R-03 | evidence |
|---|---|---|
| T1 Levels line | fixed (R-02) | left over: `ux/adapter.json` `levels.run` still lists L1 and L7 without saying where they run |
| T2 problem key = rule + first node | not fixed, not exercised | `report.spec.ts:86`, `layout.ts:335`; this round has 0 problems |
| T3 problems column summed | fixed (R-02) | |
| T4 completion and problems merged | partly fixed | `round.json` `pass` and the contact-sheet captions still use `ok()` (`report.spec.ts:112,186`) |
| T5 contract skips svg descendants | not fixed | `layout.ts:303`; § 2 item 3 |
| T6 steers never counted | documented, not changed | still a ratchet key with value 0 in 10 baseline rows |
| T7 slice truth | fixed (R-02) | |
| T8 dirty check | fixed (R-02) | |
| T9 open findings counted before the reviews; old trend rows never corrected | not fixed | `report.spec.ts:200-204`; the R-01 row still says 0/0/0 (true value 1/7/2). R-02 says 0/3/2, against 0/3/6 once its reviews filed UXF-011 to 014. R-03's 0/1/3 stands until this round's reviews file theirs |
| T10 settle before start; run count | fixed (R-02) | |
| T11 contact sheet | partly fixed | still completion frames only (`report.spec.ts:117`, title "completion frames"); SKILL.md asks for key moments |
| T12 cumulative layout_shift | documented, not changed | tolerance 0.01 on a cumulative value |
| T13 completion column is the glance after scrolling | not fixed | `report.spec.ts:144`. Input: `target/ux/measure/failing-check-1280x720-light.json` `look the target: 2`, `...-1024x768-*.json` and `...-390x844-*.json` `3`, `agent-lane-390x844-*.json` lane glance 2 |
| T14 worst-moment shot not checked for the problem's element | not fixed, not exercised | `report.spec.ts:99-105`; no worst moments this round |
| T15 baseline written just before the round | fixed in effect | `ux/baseline.json` holds R-02's values; the main-baseline check ran and passed (`target/ux-r03/check-app-before.log`, test 38). The report still does not say where the base came from (T17) |
| T16 no "did the last change set move" section | not fixed | `report.spec.ts` reads the last round only for metric cells. Input: § 1 rule-4 table, where 4 movements are visible only in the frames and the run counts |

New:

- **T17** `ui/app/e2e/report.spec.ts:159-162` prints `(base b)` with no tolerance and no verdict.
  Input: this round's 11 `reading_load` cells, such as "142 (base 139) (R-02 139)". They read as
  worse than the ratchet, yet all are within tolerance and the ratchet passes. A reader cannot tell
  a held ratchet from a broken one without opening `ux/baseline.json`. The tolerance itself (5 % of
  `reading_load`) lets a +3-word change pass unremarked. The report could print the delta and
  "within" or "beyond".
- **T18** `ux/round.sh:11` (`rm -rf target/ux/measure`) deletes the last round's raw run files and
  148 of its 158 frames. Only the 10 completion frames are copied into the round dir. Two records cite
  `target/ux/measure/...` as evidence: UXF-012 (`target/ux/measure/failing-check-1440x900-light.json`,
  `target/ux/measure/shots/failing-check-1440x900-dark-02.jpg`) and UXF-013 (`target/ux/measure/failing-check-1280x720-light.json of R-02`).
  The R-02 review does the same. Those paths now hold R-03's files, so R-02's evidence can no longer
  be recomputed. SKILL.md § 3.1 says to keep the raw recording. Input: R-02's review cites
  `target/ux/measure/shots/failing-check-1280x720-light-01.jpg`, and this round's file of that name
  is a different run. The 50 raw run JSONs (about 50 KB) could be kept in `ux/rounds/R-nn/raw/`.
- **T19** `ui/app/e2e/scenarios.ts:68-71`, the truth of find-session-by-search, checks only the
  list rows. UXF-006's fix (the heading and the figures follow the search) is therefore invisible to
  every round number. A regression there passes the round and is caught only by `findings.spec.ts`.
  Input: `target/ux/measure/shots/find-session-by-search-1280x720-light-02.jpg` against the truth in
  `ux/scenarios/find-session-by-search/scenario.json` (rows only).

## 4. Caveats to send with the round

- No people, no survey, no recordings of people, no paid level. Every run is a bot on synthetic
  fixtures. A run's "recording" is its screenshots plus the bot log.
- R-03 measured R-02's change set (commit e67e964, which is 0d88ad4 plus a product rename that
  changes no visible word count).
- The base is R-02's values. 11 `reading_load` cells are 1.5 to 3.5 words higher, all within the
  5 % tolerance, and the ratchet passes.
- "Clean" means no layout or axe problem. Gate 1 is in its docs-site form. The keyboard gate
  passed in `task check:app` on the same commit, outside the round. Gate 4 is not measured.
- "glance 1" is the end state. failing-check needs a scroll at 1280x720 (UXF-013, open, unchanged).
- Zero problems is true. It also leaves T2, T14 and the failing-run caption untested this round.
- 4 of R-02's 5 changes moved their targets visibly. UXF-008 is held only by the gate.
- Three visible defects pass every check (§ 2 items 1 to 3). One of them (item 1) was introduced by
  R-02's UXF-009 change.
- `screen_only.steers` and `glance_cost.median` carry no signal. `reading_load` depends on the
  viewport. `layout_shift` is cumulative.
- No card rotates. UXF-010, 012 and 014 came from review probes, not from any of the 50 runs.
- The trend's open counts for R-01 and R-02 are stale (T9). The raw evidence that UXF-012 and
  UXF-013 cite under `target/ux/measure/` is now R-03's (T18). UXF-013's screenshot field names a
  1440x900 frame for a 1280x720 defect.

## 5. Decision

No decision this round: no design decision is open, and the round dir holds no measurements of an A
and a B.

Decision: no view, no design decision is open in R-03 and the round measured one version only.
