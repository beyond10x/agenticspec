# R-07 report

Date 2026-11-29. App at commit de16166 with uncommitted changes. Fixtures: ui/fixtures (synthetic). Written by ux/round.sh. Raw run files: `raw/`.

- Uncommitted in the app (ui/app/src): `ui/app/src/testing/fixtures.test.ts`.
- Uncommitted in the round's tools, cards and adapter: `ui/app/e2e/findings.spec.ts`, `ui/app/e2e/keyboard.spec.ts`, `ui/app/e2e/records.spec.ts`, `ui/app/e2e/report.spec.ts`, `ui/app/e2e/round-lib.test.ts`, `ui/app/e2e/round-lib.ts`, `ui/app/e2e/scenarios.ts`, `ux/adapter.json`, `ux/scenarios/quiet-session/scenario.json`, `ui/app/e2e/tsconfig.json`, `ux/scenarios/sub-agent-tools/`. A number that moved with no change in the app moved with these.

## Scenarios

- Summed (8): find-session-by-search, slice-kpi-averages, failing-check, agent-lane, embed-session, back-to-list, refused-call, quiet-session. Rotating: sub-agent-tools.
- The summed set changed since R-06/round-after.json: + quiet-session. The trend's sums and pass counts move with it, whatever the app does.

## Card expectations and what checks them

18 of 19 expectations are checked; a run is right only as far as these reach.

| scenario | expectation | checked by |
|---|---|---|
| find-session-by-search | the matching row is the only row | truth: the rows are exactly the matching one |
| find-session-by-search | the search box and the time slice stay in view | gate 2: the search box and the time slice |
| slice-kpi-averages | the chosen slice is shown as pressed | truth: the slice is pressed |
| slice-kpi-averages | both tiles are in view after the change | completion: the tiles in view |
| failing-check | the failing check is listed before the passed ones | truth: the found check is the first one |
| failing-check | its status is said in words | truth: its status word |
| agent-lane | the chosen lane is marked as chosen | truth: the lane is pressed |
| agent-lane | its cost is shown beside its name | truth, in part: the cost is in the timeline, not checked to stand beside the name |
| embed-session | no top bar in the frame | truth: no top bar |
| embed-session | the timeline is in view without scrolling | completion: the timeline in view |
| back-to-list | the search box still holds the search | truth: the search box value |
| back-to-list | the slice is still the one chosen | truth: the pressed slice |
| back-to-list | the list shows the same match | truth: the rows |
| refused-call | the refused decision stands out from the accepted ones | none: no check compares the refused row with the accepted ones |
| refused-call | its row says which agent asked and what refused it, in view | truth: its agent and what refused it; completion: in view |
| quiet-session | a session without tool calls still reads as finished, not as broken or empty | truth: the key events end with the turn end |
| quiet-session | the check on waiting says its verdict in words, in view | truth: the status word; completion: in view |
| sub-agent-tools | the event log follows the chosen agent and says so | truth: the log names the agent it is narrowed to |
| sub-agent-tools | the agent's one tool call is the only row, with its tool, in view | truth: one row, its tool and agent; completion: in view |

## Levels

- This report: L2 layout contract and axe-core at every moment, L3 screen-only user, on every scenario, viewport and theme.
- Outside it: L1 unit tests and the gates run in `task check:app` (the keyboard half of gate 5 too); L7, the two review agents, write review-heuristics.md and review-report.md after this report.
- Not run: L0 (the UI has no guidance cue), L4 and L5 (paid levels), L6 and L8 (people).
- So: no survey, no recordings of people, no probe misses. Each run's recording is its screenshots and the bot's log in round.json and raw/.

## Gates at the gating viewports

- 32 of 36 runs complete: the target in view and right.
- 36 of 36 runs are clean: no layout or axe problem at any moment.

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
| quiet-session | 1440x900 | dark | 1 | 0 | no | 0 |
| quiet-session | 1440x900 | light | 1 | 0 | no | 0 |
| quiet-session | 1280x720 | dark | 1 | 0 | no | 0 |
| quiet-session | 1280x720 | light | 1 | 0 | no | 0 |
| refused-call | 1440x900 | dark | 1 | 2 | yes | 0 |
| refused-call | 1440x900 | light | 1 | 2 | yes | 0 |
| refused-call | 1280x720 | dark | 1 | 2 | yes | 0 |
| refused-call | 1280x720 | light | 1 | 2 | yes | 0 |
| slice-kpi-averages | 1440x900 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1440x900 | light | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1280x720 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1280x720 | light | 1 | 0 | yes | 0 |
| sub-agent-tools | 1440x900 | dark | 1 | 2 | yes | 0 |
| sub-agent-tools | 1440x900 | light | 1 | 2 | yes | 0 |
| sub-agent-tools | 1280x720 | dark | 1 | 2 | yes | 0 |
| sub-agent-tools | 1280x720 | light | 1 | 2 | yes | 0 |

## Measured-only viewports (not gated)

- 48 of 54 runs complete.
- 54 of 54 runs are clean.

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
| quiet-session | 1920x1080 | dark | 1 | 0 | no | 0 |
| quiet-session | 1920x1080 | light | 1 | 0 | no | 0 |
| quiet-session | 1024x768 | dark | 1 | 0 | no | 0 |
| quiet-session | 1024x768 | light | 1 | 0 | no | 0 |
| quiet-session | 390x844 | dark | 1 | 1 | no | 0 |
| quiet-session | 390x844 | light | 1 | 1 | no | 0 |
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
| sub-agent-tools | 1920x1080 | dark | 1 | 2 | yes | 0 |
| sub-agent-tools | 1920x1080 | light | 1 | 2 | yes | 0 |
| sub-agent-tools | 1024x768 | dark | 1 | 2 | yes | 0 |
| sub-agent-tools | 1024x768 | light | 1 | 2 | yes | 0 |
| sub-agent-tools | 390x844 | dark | 1 | 3 | yes | 0 |
| sub-agent-tools | 390x844 | light | 1 | 3 | yes | 0 |

## Problems seen

none

## Metrics, light theme (lower is better)

Each cell: the value; the baseline of `ux/baseline.json` with the difference and whether it is within the tolerance, beyond it, or better (to be taken into the baseline); the value of R-06/round-after.json (marked R-06) where it differs.

| scenario | screen_only.actions | screen_only.looks | screen_only.time_to_act_steps.max | glance_cost.median | glance_cost.p95 | reading_load.max | reading_load.median | layout_shift.score |
|---|---|---|---|---|---|---|---|---|
| agent-lane@1440x900 | 2 (base 2) | 3 (base 3) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 202 (base 194, +8 within 9.7) | 201 (base 193, +8 within 9.65) | 0.0001 (base 0.0001) |
| agent-lane@1280x720 | 2 (base 2) | 3 (base 3) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 141 (base 139, +2 within 6.95) | 0.0002 (base 0.0002) |
| back-to-list@1440x900 | 4 (base 4) | 4 (base 4) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 166 (base 164, +2 within 8.2) | 124 (base 124) | 0.0051 (base 0.0051) |
| back-to-list@1280x720 | 4 (base 4) | 4 (base 4) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 142) | 123 (base 123.5, -0.5 within 6.18) | 0.0081 (base 0.0081) |
| embed-session@1440x900 | 0 (base 0) | 1 (base 1) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 217 (base 210, +7 within 10.5) | 217 (base 210, +7 within 10.5) | 0 (base 0) |
| embed-session@1280x720 | 0 (base 0) | 1 (base 1) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 192 (base 187, +5 within 9.35) | 192 (base 187, +5 within 9.35) | 0 (base 0) |
| failing-check@1440x900 | 1 (base 1) | 2 (base 2) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 201 (base 193, +8 within 9.65) | 171.5 (base 166, +5.5 within 8.3) | 0.0001 (base 0.0001) |
| failing-check@1280x720 | 2 (base 2) | 3 (base 3) | 1 (base 1) | 1 (base 1) | 2 (base 2) | 158 (base 155, +3 within 7.75) | 142 (base 139, +3 within 6.95) | 0.0002 (base 0.0002) |
| find-session-by-search@1440x900 | 2 (base 2) | 2 (base 2) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 124 (base 120.5, +3.5 within 6.03) | 0.0051 (base 0.0047, +0.0004 within 0.01) |
| find-session-by-search@1280x720 | 2 (base 2) | 2 (base 2) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 124 (base 120.5, +3.5 within 6.03) | 0.0081 (base 0.0074, +0.0007 within 0.01) |
| quiet-session@1440x900 | 1 (no base: the ratchet fails until it is written) | 2 (no base: the ratchet fails until it is written) | 1 (no base: the ratchet fails until it is written) | 1 (no base: the ratchet fails until it is written) | 1 (no base: the ratchet fails until it is written) | 146 (no base: the ratchet fails until it is written) | 144 (no base: the ratchet fails until it is written) | 0.0001 (no base: the ratchet fails until it is written) |
| quiet-session@1280x720 | 1 (no base: the ratchet fails until it is written) | 2 (no base: the ratchet fails until it is written) | 1 (no base: the ratchet fails until it is written) | 1 (no base: the ratchet fails until it is written) | 1 (no base: the ratchet fails until it is written) | 142 (no base: the ratchet fails until it is written) | 137.5 (no base: the ratchet fails until it is written) | 0.0002 (no base: the ratchet fails until it is written) |
| refused-call@1440x900 | 4 (base 4) | 5 (base 5) | 2 (base 2) | 1 (base 1) | 3 (base 3) | 209 (base 204, +5 within 10.2) | 206 (base 201, +5 within 10.05) | 0.0001 (base 0.0001) |
| refused-call@1280x720 | 4 (base 4) | 5 (base 5) | 2 (base 2) | 1 (base 1) | 3 (base 3) | 174 (base 169, +5 within 8.45) | 164 (base 159, +5 within 7.95) | 0.0002 (base 0.0002) |
| slice-kpi-averages@1440x900 | 1 (base 1) | 2 (base 2) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 142 (base 139, +3 within 6.95) | 0.0001 (base 0.0001) |
| slice-kpi-averages@1280x720 | 1 (base 1) | 2 (base 2) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 142 (base 139, +3 within 6.95) | 0.0002 (base 0.0002) |
| sub-agent-tools@1440x900 | 5 (rotating card, not ratcheted) | 6 (rotating card, not ratcheted) | 2 (rotating card, not ratcheted) | 1 (rotating card, not ratcheted) | 3 (rotating card, not ratcheted) | 206 (rotating card, not ratcheted) | 201.5 (rotating card, not ratcheted) | 0.0001 (rotating card, not ratcheted) |
| sub-agent-tools@1280x720 | 5 (rotating card, not ratcheted) | 6 (rotating card, not ratcheted) | 2 (rotating card, not ratcheted) | 1 (rotating card, not ratcheted) | 3 (rotating card, not ratcheted) | 160 (rotating card, not ratcheted) | 151 (rotating card, not ratcheted) | 0.0002 (rotating card, not ratcheted) |

## What moved since R-06/round-after.json

- run quiet-session 1024x768 dark: complete yes to no
- run quiet-session 1024x768 light: complete yes to no
- run quiet-session 1280x720 dark: complete yes to no
- run quiet-session 1280x720 light: complete yes to no
- run quiet-session 1440x900 dark: complete yes to no
- run quiet-session 1440x900 light: complete yes to no
- run quiet-session 1920x1080 dark: complete yes to no
- run quiet-session 1920x1080 light: complete yes to no
- run quiet-session 390x844 dark: complete yes to no
- run quiet-session 390x844 light: complete yes to no
- run sub-agent-tools 1024x768 dark: new
- run sub-agent-tools 1024x768 light: new
- run sub-agent-tools 1280x720 dark: new
- run sub-agent-tools 1280x720 light: new
- run sub-agent-tools 1440x900 dark: new
- run sub-agent-tools 1440x900 light: new
- run sub-agent-tools 1920x1080 dark: new
- run sub-agent-tools 1920x1080 light: new
- run sub-agent-tools 390x844 dark: new
- run sub-agent-tools 390x844 light: new
- run agent-lane on B 1024x768 dark: gone
- run agent-lane on B 1024x768 light: gone
- run agent-lane on B 1280x720 dark: gone
- run agent-lane on B 1280x720 light: gone
- run agent-lane on B 1440x900 dark: gone
- run agent-lane on B 1440x900 light: gone
- run agent-lane on B 1920x1080 dark: gone
- run agent-lane on B 1920x1080 light: gone
- run agent-lane on B 390x844 dark: gone
- run agent-lane on B 390x844 light: gone
- run failing-check on B 1024x768 dark: gone
- run failing-check on B 1024x768 light: gone
- run failing-check on B 1280x720 dark: gone
- run failing-check on B 1280x720 light: gone
- run failing-check on B 1440x900 dark: gone
- run failing-check on B 1440x900 light: gone
- run failing-check on B 1920x1080 dark: gone
- run failing-check on B 1920x1080 light: gone
- run failing-check on B 390x844 dark: gone
- run failing-check on B 390x844 light: gone

## Worst moments

- quiet-session 1440x900 dark, completion: 0 problem(s), the run does not complete (not right: the target reads "✓ Waiting on human Passed Looks for: the main agent waited more than 30 minutes for the human", without "Turn end"). ![](shots/quiet-session-1440x900-dark-02.jpg)

## Completion frames

- agent-lane 1440x900 dark: ![](shots/agent-lane-1440x900-dark-03.jpg)
- agent-lane 1440x900 light: ![](shots/agent-lane-1440x900-light-03.jpg)
- back-to-list 1440x900 dark: ![](shots/back-to-list-1440x900-dark-04.jpg)
- back-to-list 1440x900 light: ![](shots/back-to-list-1440x900-light-04.jpg)
- embed-session 1440x900 dark: ![](shots/embed-session-1440x900-dark-01.jpg)
- embed-session 1440x900 light: ![](shots/embed-session-1440x900-light-01.jpg)
- failing-check 1440x900 dark: ![](shots/failing-check-1440x900-dark-02.jpg)
- failing-check 1440x900 light: ![](shots/failing-check-1440x900-light-02.jpg)
- find-session-by-search 1440x900 dark: ![](shots/find-session-by-search-1440x900-dark-02.jpg)
- find-session-by-search 1440x900 light: ![](shots/find-session-by-search-1440x900-light-02.jpg)
- quiet-session 1440x900 dark: ![](shots/quiet-session-1440x900-dark-02.jpg)
- quiet-session 1440x900 light: ![](shots/quiet-session-1440x900-light-02.jpg)
- refused-call 1440x900 dark: ![](shots/refused-call-1440x900-dark-05.jpg)
- refused-call 1440x900 light: ![](shots/refused-call-1440x900-light-05.jpg)
- slice-kpi-averages 1440x900 dark: ![](shots/slice-kpi-averages-1440x900-dark-02.jpg)
- slice-kpi-averages 1440x900 light: ![](shots/slice-kpi-averages-1440x900-light-02.jpg)
- sub-agent-tools 1440x900 dark: ![](shots/sub-agent-tools-1440x900-dark-06.jpg)
- sub-agent-tools 1440x900 light: ![](shots/sub-agent-tools-1440x900-light-06.jpg)

Contact sheets, key moments at 1440x900: ![light](shots/contact-light.jpg) ![dark](shots/contact-dark.jpg); completion frames at every viewport: ![light](shots/contact-light-completion.jpg) ![dark](shots/contact-dark-completion.jpg)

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
