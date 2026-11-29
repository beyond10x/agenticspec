# R-06 report, after the change set

Date 2026-11-29. App at commit 374222d with uncommitted changes. Fixtures: ui/fixtures (synthetic). Written by ux/round.sh. Raw run files: `raw-after/`.

- Uncommitted in the app (ui/app/src): `ui/app/src/components/AgentTable.vue`, `ui/app/src/components/CheckList.vue`, `ui/app/src/components/SessionTable.vue`, `ui/app/src/components/Timeline.vue`, `ui/app/src/format.test.ts`, `ui/app/src/format.ts`, `ui/app/src/pages/Overview.vue`, `ui/app/src/pages/SessionPage.vue`, `ui/app/src/router.ts`, `ui/app/src/timeline.test.ts`, `ui/app/src/timeline.ts`.
- Uncommitted in the round's tools, cards and adapter: `ui/app/e2e/findings.spec.ts`, `ui/app/e2e/gates.spec.ts`, `ui/app/e2e/harness.ts`, `ui/app/e2e/keyboard.spec.ts`, `ui/app/e2e/layout.ts`, `ui/app/e2e/measure.spec.ts`, `ui/app/e2e/ratchet.spec.ts`, `ui/app/e2e/records.spec.ts`, `ui/app/e2e/report.spec.ts`, `ui/app/e2e/round-lib.test.ts`, `ui/app/e2e/round-lib.ts`, `ui/app/e2e/scenarios.ts`, `ux/adapter.json`, `ux/baseline.json`, `ux/round.sh`, `ux/scenarios/quiet-session/`. A number that moved with no change in the app moved with these.

## Scenarios

- Summed (7): find-session-by-search, slice-kpi-averages, failing-check, agent-lane, embed-session, back-to-list, refused-call. Rotating: quiet-session.
- The summed set changed since R-06/round.json: 6 to 7 scenarios. The trend's sums and pass counts move with it, whatever the app does.

## Levels

- This report: L2 layout contract and axe-core at every moment, L3 screen-only user, on every scenario, viewport and theme.
- Outside it: L1 unit tests and the gates run in `task check:app` (the keyboard half of gate 5 too); L7, the two review agents, write review-heuristics.md and review-report.md after this report.
- Not run: L0 (the UI has no guidance cue), L4 and L5 (paid levels), L6 and L8 (people).
- So: no survey, no recordings of people, no probe misses. Each run's recording is its screenshots and the bot's log in round.json and raw/.

## Gates at the gating viewports

- 32 of 32 runs complete: the target in view and right.
- 32 of 32 runs are clean: no layout or axe problem at any moment.

End glance is where the target was at the end (1 in view); scrolls are the scroll actions the bot needed on the way.

| scenario | viewport | theme | end glance | scrolls | right | distinct problems |
|---|---|---|---|---|---|---|
| agent-lane | 1440x900 | dark | 1 | 0 | yes | 0 |
| agent-lane | 1440x900 | light | 1 | 0 | yes | 0 |
| agent-lane | 1280x720 | dark | 1 | 0 | yes | 0 |
| agent-lane | 1280x720 | light | 1 | 0 | yes | 0 |
| back-to-list | 1440x900 | dark | 1 | 0 | yes | 0 |
| back-to-list | 1440x900 | light | 1 | 0 | yes | 0 |
| back-to-list | 1280x720 | dark | 1 | 0 | yes | 0 |
| back-to-list | 1280x720 | light | 1 | 0 | yes | 0 |
| embed-session | 1440x900 | dark | 1 | 0 | yes | 0 |
| embed-session | 1440x900 | light | 1 | 0 | yes | 0 |
| embed-session | 1280x720 | dark | 1 | 0 | yes | 0 |
| embed-session | 1280x720 | light | 1 | 0 | yes | 0 |
| failing-check | 1440x900 | dark | 1 | 0 | yes | 0 |
| failing-check | 1440x900 | light | 1 | 0 | yes | 0 |
| failing-check | 1280x720 | dark | 1 | 1 | yes | 0 |
| failing-check | 1280x720 | light | 1 | 1 | yes | 0 |
| find-session-by-search | 1440x900 | dark | 1 | 0 | yes | 0 |
| find-session-by-search | 1440x900 | light | 1 | 0 | yes | 0 |
| find-session-by-search | 1280x720 | dark | 1 | 0 | yes | 0 |
| find-session-by-search | 1280x720 | light | 1 | 0 | yes | 0 |
| quiet-session | 1440x900 | dark | 1 | 0 | yes | 0 |
| quiet-session | 1440x900 | light | 1 | 0 | yes | 0 |
| quiet-session | 1280x720 | dark | 1 | 0 | yes | 0 |
| quiet-session | 1280x720 | light | 1 | 0 | yes | 0 |
| refused-call | 1440x900 | dark | 1 | 2 | yes | 0 |
| refused-call | 1440x900 | light | 1 | 2 | yes | 0 |
| refused-call | 1280x720 | dark | 1 | 2 | yes | 0 |
| refused-call | 1280x720 | light | 1 | 2 | yes | 0 |
| slice-kpi-averages | 1440x900 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1440x900 | light | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1280x720 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1280x720 | light | 1 | 0 | yes | 0 |

## Measured-only viewports (not gated)

- 48 of 48 runs complete.
- 48 of 48 runs are clean.

| scenario | viewport | theme | end glance | scrolls | right | distinct problems |
|---|---|---|---|---|---|---|
| agent-lane | 1920x1080 | dark | 1 | 0 | yes | 0 |
| agent-lane | 1920x1080 | light | 1 | 0 | yes | 0 |
| agent-lane | 1024x768 | dark | 1 | 0 | yes | 0 |
| agent-lane | 1024x768 | light | 1 | 0 | yes | 0 |
| agent-lane | 390x844 | dark | 1 | 0 | yes | 0 |
| agent-lane | 390x844 | light | 1 | 0 | yes | 0 |
| back-to-list | 1920x1080 | dark | 1 | 0 | yes | 0 |
| back-to-list | 1920x1080 | light | 1 | 0 | yes | 0 |
| back-to-list | 1024x768 | dark | 1 | 0 | yes | 0 |
| back-to-list | 1024x768 | light | 1 | 0 | yes | 0 |
| back-to-list | 390x844 | dark | 1 | 0 | yes | 0 |
| back-to-list | 390x844 | light | 1 | 0 | yes | 0 |
| embed-session | 1920x1080 | dark | 1 | 0 | yes | 0 |
| embed-session | 1920x1080 | light | 1 | 0 | yes | 0 |
| embed-session | 1024x768 | dark | 1 | 0 | yes | 0 |
| embed-session | 1024x768 | light | 1 | 0 | yes | 0 |
| embed-session | 390x844 | dark | 1 | 0 | yes | 0 |
| embed-session | 390x844 | light | 1 | 0 | yes | 0 |
| failing-check | 1920x1080 | dark | 1 | 0 | yes | 0 |
| failing-check | 1920x1080 | light | 1 | 0 | yes | 0 |
| failing-check | 1024x768 | dark | 1 | 1 | yes | 0 |
| failing-check | 1024x768 | light | 1 | 1 | yes | 0 |
| failing-check | 390x844 | dark | 1 | 1 | yes | 0 |
| failing-check | 390x844 | light | 1 | 1 | yes | 0 |
| find-session-by-search | 1920x1080 | dark | 1 | 0 | yes | 0 |
| find-session-by-search | 1920x1080 | light | 1 | 0 | yes | 0 |
| find-session-by-search | 1024x768 | dark | 1 | 0 | yes | 0 |
| find-session-by-search | 1024x768 | light | 1 | 0 | yes | 0 |
| find-session-by-search | 390x844 | dark | 1 | 0 | yes | 0 |
| find-session-by-search | 390x844 | light | 1 | 0 | yes | 0 |
| quiet-session | 1920x1080 | dark | 1 | 0 | yes | 0 |
| quiet-session | 1920x1080 | light | 1 | 0 | yes | 0 |
| quiet-session | 1024x768 | dark | 1 | 0 | yes | 0 |
| quiet-session | 1024x768 | light | 1 | 0 | yes | 0 |
| quiet-session | 390x844 | dark | 1 | 1 | yes | 0 |
| quiet-session | 390x844 | light | 1 | 1 | yes | 0 |
| refused-call | 1920x1080 | dark | 1 | 2 | yes | 0 |
| refused-call | 1920x1080 | light | 1 | 2 | yes | 0 |
| refused-call | 1024x768 | dark | 1 | 2 | yes | 0 |
| refused-call | 1024x768 | light | 1 | 2 | yes | 0 |
| refused-call | 390x844 | dark | 1 | 3 | yes | 0 |
| refused-call | 390x844 | light | 1 | 3 | yes | 0 |
| slice-kpi-averages | 1920x1080 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1920x1080 | light | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1024x768 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1024x768 | light | 1 | 0 | yes | 0 |
| slice-kpi-averages | 390x844 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 390x844 | light | 1 | 0 | yes | 0 |

## Problems seen

none

## Metrics, light theme (lower is better)

Each cell: the value; the baseline of `ux/baseline.json` with the difference and whether it is within the tolerance, beyond it, or better (to be taken into the baseline); the value of R-06/round.json (marked R-06) where it differs.

| scenario | screen_only.actions | screen_only.looks | screen_only.time_to_act_steps.max | glance_cost.median | glance_cost.p95 | reading_load.max | reading_load.median | layout_shift.score |
|---|---|---|---|---|---|---|---|---|
| agent-lane@1440x900 | 2 (base 2) | 3 (base 3) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 202 (base 194, +8 within 9.7) (R-06 197) | 201 (base 193, +8 within 9.65) (R-06 196) | 0.0001 (base 0.0001) |
| agent-lane@1280x720 | 2 (base 2) | 3 (base 3) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 141 (base 139, +2 within 6.95) | 0.0002 (base 0.0002) |
| back-to-list@1440x900 | 4 (base 4) | 4 (base 4) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 166 (base 164, +2 within 8.2) (R-06 164) | 124 (base 124) | 0.0051 (base 0.0051) |
| back-to-list@1280x720 | 4 (base 4) | 4 (base 4) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 142) | 123 (base 123.5, -0.5 within 6.18) (R-06 123.5) | 0.0081 (base 0.0081) |
| embed-session@1440x900 | 0 (base 0) | 1 (base 1) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 217 (base 210, +7 within 10.5) (R-06 213) | 217 (base 210, +7 within 10.5) (R-06 213) | 0 (base 0) |
| embed-session@1280x720 | 0 (base 0) | 1 (base 1) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 192 (base 187, +5 within 9.35) (R-06 190) | 192 (base 187, +5 within 9.35) (R-06 190) | 0 (base 0) |
| failing-check@1440x900 | 1 (base 1) | 2 (base 2) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 201 (base 193, +8 within 9.65) (R-06 196) | 171.5 (base 166, +5.5 within 8.3) (R-06 169) | 0.0001 (base 0.0001) |
| failing-check@1280x720 | 2 (base 2) | 3 (base 3) | 1 (base 1) | 1 (base 1) | 2 (base 2) | 158 (base 155, +3 within 7.75) | 142 (base 139, +3 within 6.95) | 0.0002 (base 0.0002) |
| find-session-by-search@1440x900 | 2 (base 2) | 2 (base 2) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 124 (base 120.5, +3.5 within 6.03) | 0.0051 (base 0.0047, +0.0004 within 0.01) |
| find-session-by-search@1280x720 | 2 (base 2) | 2 (base 2) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 124 (base 120.5, +3.5 within 6.03) | 0.0081 (base 0.0074, +0.0007 within 0.01) |
| quiet-session@1440x900 | 1 (rotating card, not ratcheted) | 2 (rotating card, not ratcheted) | 1 (rotating card, not ratcheted) | 1 (rotating card, not ratcheted) | 1 (rotating card, not ratcheted) | 146 (rotating card, not ratcheted) | 144 (rotating card, not ratcheted) | 0.0001 (rotating card, not ratcheted) |
| quiet-session@1280x720 | 1 (rotating card, not ratcheted) | 2 (rotating card, not ratcheted) | 1 (rotating card, not ratcheted) | 1 (rotating card, not ratcheted) | 1 (rotating card, not ratcheted) | 142 (rotating card, not ratcheted) | 137.5 (rotating card, not ratcheted) | 0.0002 (rotating card, not ratcheted) |
| refused-call@1440x900 | 4 (base 4) | 5 (base 5) | 2 (base 2) | 1 (base 1) | 3 (base 3) | 209 (base 204, +5 within 10.2) (R-06 204) | 206 (base 201, +5 within 10.05) (R-06 201) | 0.0001 (base 0.0001) |
| refused-call@1280x720 | 4 (base 4) | 5 (base 5) | 2 (base 2) | 1 (base 1) | 3 (base 3) | 174 (base 169, +5 within 8.45) (R-06 169) | 164 (base 159, +5 within 7.95) (R-06 159) | 0.0002 (base 0.0002) |
| slice-kpi-averages@1440x900 | 1 (base 1) | 2 (base 2) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 142 (base 139, +3 within 6.95) | 0.0001 (base 0.0001) |
| slice-kpi-averages@1280x720 | 1 (base 1) | 2 (base 2) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 142 (base 139, +3 within 6.95) | 0.0002 (base 0.0002) |

## What moved since R-06/round.json

- metric agent-lane@1440x900 reading_load.max: 197 to 202
- metric agent-lane@1440x900 reading_load.median: 196 to 201
- metric back-to-list@1280x720 reading_load.median: 123.5 to 123
- metric back-to-list@1440x900 reading_load.max: 164 to 166
- metric embed-session@1280x720 reading_load.max: 190 to 192
- metric embed-session@1280x720 reading_load.median: 190 to 192
- metric embed-session@1440x900 reading_load.max: 213 to 217
- metric embed-session@1440x900 reading_load.median: 213 to 217
- metric failing-check@1440x900 reading_load.max: 196 to 201
- metric failing-check@1440x900 reading_load.median: 169 to 171.5
- metric refused-call@1280x720 reading_load.max: 169 to 174
- metric refused-call@1280x720 reading_load.median: 159 to 164
- metric refused-call@1440x900 reading_load.max: 204 to 209
- metric refused-call@1440x900 reading_load.median: 201 to 206

## Decision R-03-D1: A against B (UXF-013)

B: with a found check, the Agents and Checks row stands above the timeline on the session page; built behind the address parameter `layout=b`. A is the default.

- B at the gating viewports: 8 of 8 runs complete, 8 of 8 clean.
- B at the measured-only viewports: 12 of 12 complete, 12 of 12 clean.

| scenario | key | A | B | B against A |
|---|---|---|---|---|
| agent-lane@1280x720 | screen_only.actions | 2 | 3 | worse beyond tolerance |
| agent-lane@1280x720 | screen_only.looks | 3 | 4 | worse beyond tolerance |
| agent-lane@1280x720 | screen_only.time_to_act_steps.max | 1 | 2 | worse beyond tolerance |
| agent-lane@1280x720 | glance_cost.p95 | 1 | 3 | worse beyond tolerance |
| agent-lane@1280x720 | reading_load.max | 142 | 197 | worse beyond tolerance |
| agent-lane@1280x720 | reading_load.median | 141 | 190.5 | worse beyond tolerance |
| failing-check@1280x720 | screen_only.actions | 2 | 1 | better beyond tolerance |
| failing-check@1280x720 | screen_only.looks | 3 | 2 | better beyond tolerance |
| failing-check@1280x720 | glance_cost.p95 | 2 | 1 | better beyond tolerance |
| failing-check@1280x720 | reading_load.max | 158 | 185 | worse beyond tolerance |
| failing-check@1280x720 | reading_load.median | 142 | 163.5 | worse beyond tolerance |

Keys not listed are equal on A and B. Problems seen on B:

none

B at the measured-only viewports:

| scenario | viewport | theme | end glance | scrolls | right | distinct problems |
|---|---|---|---|---|---|---|
| agent-lane on B | 1920x1080 | dark | 1 | 0 | yes | 0 |
| agent-lane on B | 1920x1080 | light | 1 | 0 | yes | 0 |
| agent-lane on B | 1024x768 | dark | 1 | 1 | yes | 0 |
| agent-lane on B | 1024x768 | light | 1 | 1 | yes | 0 |
| agent-lane on B | 390x844 | dark | 1 | 1 | yes | 0 |
| agent-lane on B | 390x844 | light | 1 | 1 | yes | 0 |
| failing-check on B | 1920x1080 | dark | 1 | 0 | yes | 0 |
| failing-check on B | 1920x1080 | light | 1 | 0 | yes | 0 |
| failing-check on B | 1024x768 | dark | 1 | 0 | yes | 0 |
| failing-check on B | 1024x768 | light | 1 | 0 | yes | 0 |
| failing-check on B | 390x844 | dark | 1 | 1 | yes | 0 |
| failing-check on B | 390x844 | light | 1 | 1 | yes | 0 |

Frames after the session opens, every gating viewport, light theme:

- agent-lane 1440x900: A ![](shots-after/decision-a-agent-lane-1440x900.jpg) B ![](shots-after/decision-b-agent-lane-1440x900.jpg)
- agent-lane 1280x720: A ![](shots-after/decision-a-agent-lane-1280x720.jpg) B ![](shots-after/decision-b-agent-lane-1280x720.jpg)
- failing-check 1440x900: A ![](shots-after/decision-a-failing-check-1440x900.jpg) B ![](shots-after/decision-b-failing-check-1440x900.jpg)
- failing-check 1280x720: A ![](shots-after/decision-a-failing-check-1280x720.jpg) B ![](shots-after/decision-b-failing-check-1280x720.jpg)

## Worst moments

none

## Completion frames

- agent-lane 1440x900 dark: ![](shots-after/agent-lane-1440x900-dark-03.jpg)
- agent-lane 1440x900 light: ![](shots-after/agent-lane-1440x900-light-03.jpg)
- back-to-list 1440x900 dark: ![](shots-after/back-to-list-1440x900-dark-04.jpg)
- back-to-list 1440x900 light: ![](shots-after/back-to-list-1440x900-light-04.jpg)
- embed-session 1440x900 dark: ![](shots-after/embed-session-1440x900-dark-01.jpg)
- embed-session 1440x900 light: ![](shots-after/embed-session-1440x900-light-01.jpg)
- failing-check 1440x900 dark: ![](shots-after/failing-check-1440x900-dark-02.jpg)
- failing-check 1440x900 light: ![](shots-after/failing-check-1440x900-light-02.jpg)
- find-session-by-search 1440x900 dark: ![](shots-after/find-session-by-search-1440x900-dark-02.jpg)
- find-session-by-search 1440x900 light: ![](shots-after/find-session-by-search-1440x900-light-02.jpg)
- quiet-session 1440x900 dark: ![](shots-after/quiet-session-1440x900-dark-02.jpg)
- quiet-session 1440x900 light: ![](shots-after/quiet-session-1440x900-light-02.jpg)
- refused-call 1440x900 dark: ![](shots-after/refused-call-1440x900-dark-05.jpg)
- refused-call 1440x900 light: ![](shots-after/refused-call-1440x900-light-05.jpg)
- slice-kpi-averages 1440x900 dark: ![](shots-after/slice-kpi-averages-1440x900-dark-02.jpg)
- slice-kpi-averages 1440x900 light: ![](shots-after/slice-kpi-averages-1440x900-light-02.jpg)

Contact sheets, key moments at 1440x900: ![light](shots-after/contact-light.jpg) ![dark](shots-after/contact-dark.jpg); completion frames at every viewport: ![light](shots-after/contact-light-completion.jpg) ![dark](shots-after/contact-dark-completion.jpg)

## Findings

As of this report; the review agents file theirs after it.

- UXF-001 S1 closed, found on A: The event filter chips carry aria-pressed on role radio
- UXF-002 S2 closed, found on A: The timeline is an image that holds buttons
- UXF-003 S2 closed, found on A: Muted notes fall below 4.5:1 contrast
- UXF-004 S2 closed, found on A: A tile note is cut off with no way to read it whole
- UXF-005 S2 closed, found on A: The embed page jumps while it loads
- UXF-006 S2 closed, found on A: With a search, the figures and the heading still count every session in the slice
- UXF-007 S2 closed, found on A: The lane label hides its cost on a narrow screen and prints it at 11 px elsewhere
- UXF-008 S3 closed, found on A: The timeline answers the pointer only; Space on a lane scrolls the page away
- UXF-009 S3 closed, found on A: One figure has two names across the pages, and some labels are raw or wrongly plural
- UXF-010 S2 closed, found on A: Back to the list forgets the search
- UXF-011 S3 closed, found on A: On a narrow screen the event log cuts two cells and its cost column with no way to read them
- UXF-012 S3 closed, found on A: A check's status is a bare count, "Unknown · 1 (1 possible)", that says neither what was counted nor what unknown means
- UXF-013 S3 open, found on A: At 1280x720 the failing check is below the fold after opening the session
- UXF-014 S3 closed, found on A: The details of a timeline mark show on mouse hover only
- UXF-015 S3 closed, found on A: The tile trend marks carry no period or scale, and at 24 h they push two tile labels onto two lines
- UXF-016 S3 closed, found on A: On a narrow screen the search box moves down while the user types in it
- UXF-017 S3 closed, found on A: The Agents table's "Active 20 min" stands beside "Agent working time 1 min" with no word that tells the two durations apart
- UXF-018 S3 closed, found on A: On the embed page the timeline's last time label reaches the card border at 1440x900 and crosses it at 1280x720
- UXF-019 S3 closed, found on A: On a phone the lane of the chosen agent is only partly in view after the session opens
- UXF-020 S3 closed, found on A: On the session page of Fix the planner the timeline's last time label runs past its plot, and at 390x844 it is cut at the card's edge
- UXF-021 S3 open, found on B: On version B the lanes of the timeline are below the fold at 1280x720, 1024x768 and 390x844, so choosing an agent takes one more scroll
- UXF-022 S3 closed, found on A: Back on the list, the keyboard starts again at the top of the page, not at the session the user left
- UXF-023 S3 closed, found on both: At 1024x768 the Agents table breaks the model name over three lines and the agent name over two
- UXF-024 S3 closed, found on both: A session that starts and ends in the same minute shows its time as a range from a time to the same time
- UXF-025 S2 closed, found on both: On a phone the event log drops its Agent column, so the refused decision does not say which agent asked
- UXF-026 S3 closed, found on both: The tile note "1 refused" leads nowhere; the refused call is in the event log, four cards further down
- UXF-027 S3 closed, found on A: On the embed page the timeline's last two time labels print over each other at 1280x720 and 1440x900
- UXF-028 S3 open, found on both: The event filters are radios that ignore the arrow keys, and each of the ten is its own Tab stop
- UXF-029 S3 open, found on both: The event log's columns move sideways at each filter press
- UXF-030 S3 open, found on both: The answers of three cards print at 12 to 12.5 px, under the 14 px of key data
- UXF-031 S3 closed, found on both: At 1024x768 the sixth figure tile of the session page wraps alone onto a second row and pushes everything below it down 118 px
- UXF-032 S3 closed, found on both: The session page's Agents table drops the refusal that the list shows beside the tool calls
- UXF-033 S2 closed, found on both: A passed check prints what it looks for as if it had happened, so "Passed" stands beside "the main agent waited more than 30 minutes for the human"
- UXF-034 S3 open, found on A: A session with one model turn and no tool calls shows the agent's work nowhere on its lane, and its Key events end at the human's prompt
