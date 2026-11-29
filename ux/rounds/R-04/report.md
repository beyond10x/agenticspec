# R-04 report

Date 2026-11-29. App at commit c48aed9 with uncommitted changes in ui/ or ux/. Fixtures: ui/fixtures (synthetic). Written by ux/round.sh. Raw run files: `raw/`.

## Levels

- This report: L2 layout contract and axe-core at every moment, L3 screen-only user, on every scenario, viewport and theme.
- Outside it: L1 unit tests and the gates run in `task check:app` (the keyboard half of gate 5 too); L7, the two review agents, write review-heuristics.md and review-report.md after this report.
- Not run: L0 (the UI has no guidance cue), L4 and L5 (paid levels), L6 and L8 (people).
- So: no survey, no recordings of people, no probe misses. Each run's recording is its screenshots and the bot's log in round.json and raw/.

## Gates at the gating viewports

- 20 of 24 runs complete: the target in view and right.
- 16 of 24 runs are clean: no layout or axe problem at any moment.

End glance is where the target was at the end (1 in view); scrolls are the scroll actions the bot needed on the way.

| scenario | viewport | theme | end glance | scrolls | right | distinct problems |
|---|---|---|---|---|---|---|
| agent-lane | 1440x900 | dark | 1 | 0 | yes | 0 |
| agent-lane | 1440x900 | light | 1 | 0 | yes | 0 |
| agent-lane | 1280x720 | dark | 1 | 0 | yes | 0 |
| agent-lane | 1280x720 | light | 1 | 0 | yes | 0 |
| back-to-list | 1440x900 | dark | 1 | 0 | no | 1 |
| back-to-list | 1440x900 | light | 1 | 0 | no | 1 |
| back-to-list | 1280x720 | dark | 1 | 0 | no | 1 |
| back-to-list | 1280x720 | light | 1 | 0 | no | 1 |
| embed-session | 1440x900 | dark | 1 | 0 | yes | 1 |
| embed-session | 1440x900 | light | 1 | 0 | yes | 1 |
| embed-session | 1280x720 | dark | 1 | 0 | yes | 1 |
| embed-session | 1280x720 | light | 1 | 0 | yes | 1 |
| failing-check | 1440x900 | dark | 1 | 0 | yes | 0 |
| failing-check | 1440x900 | light | 1 | 0 | yes | 0 |
| failing-check | 1280x720 | dark | 1 | 1 | yes | 0 |
| failing-check | 1280x720 | light | 1 | 1 | yes | 0 |
| find-session-by-search | 1440x900 | dark | 1 | 0 | yes | 0 |
| find-session-by-search | 1440x900 | light | 1 | 0 | yes | 0 |
| find-session-by-search | 1280x720 | dark | 1 | 0 | yes | 0 |
| find-session-by-search | 1280x720 | light | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1440x900 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1440x900 | light | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1280x720 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1280x720 | light | 1 | 0 | yes | 0 |

## Measured-only viewports (not gated)

- 30 of 36 runs complete.
- 28 of 36 runs are clean.

| scenario | viewport | theme | end glance | scrolls | right | distinct problems |
|---|---|---|---|---|---|---|
| agent-lane | 1920x1080 | dark | 1 | 0 | yes | 0 |
| agent-lane | 1920x1080 | light | 1 | 0 | yes | 0 |
| agent-lane | 1024x768 | dark | 1 | 0 | yes | 0 |
| agent-lane | 1024x768 | light | 1 | 0 | yes | 0 |
| agent-lane | 390x844 | dark | 1 | 1 | yes | 0 |
| agent-lane | 390x844 | light | 1 | 1 | yes | 0 |
| back-to-list | 1920x1080 | dark | 1 | 0 | no | 1 |
| back-to-list | 1920x1080 | light | 1 | 0 | no | 1 |
| back-to-list | 1024x768 | dark | 1 | 0 | no | 1 |
| back-to-list | 1024x768 | light | 1 | 0 | no | 1 |
| back-to-list | 390x844 | dark | 1 | 0 | no | 1 |
| back-to-list | 390x844 | light | 1 | 0 | no | 1 |
| embed-session | 1920x1080 | dark | 1 | 0 | yes | 1 |
| embed-session | 1920x1080 | light | 1 | 0 | yes | 1 |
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
| slice-kpi-averages | 1920x1080 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1920x1080 | light | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1024x768 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1024x768 | light | 1 | 0 | yes | 0 |
| slice-kpi-averages | 390x844 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 390x844 | light | 1 | 0 | yes | 0 |

## Problems seen

- svg text runs past its svg: text.tick "11:00:30" (10: back-to-list 1024x768 dark (measured), back-to-list 1024x768 light (measured), back-to-list 1280x720 dark, back-to-list 1280x720 light, back-to-list 1440x900 dark, back-to-list 1440x900 light, back-to-list 1920x1080 dark (measured), back-to-list 1920x1080 light (measured), back-to-list 390x844 dark (measured), back-to-list 390x844 light (measured))
- svg text runs past its svg: text.tick "10:20:20" (6: embed-session 1280x720 dark, embed-session 1280x720 light, embed-session 1440x900 dark, embed-session 1440x900 light, embed-session 1920x1080 dark (measured), embed-session 1920x1080 light (measured))

## Metrics, light theme (lower is better)

Each cell: the value; the baseline of `ux/baseline.json` with the difference and whether it is within the tolerance, beyond it, or better (to be taken into the baseline); R-03's value where it differs.

| scenario | screen_only.actions | screen_only.looks | screen_only.steers | screen_only.time_to_act_steps.max | glance_cost.median | glance_cost.p95 | reading_load.max | reading_load.median | layout_shift.score |
|---|---|---|---|---|---|---|---|---|---|
| agent-lane@1440x900 | 2 (base 2) | 3 (base 3) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 197 (base 194, +3 within 9.7) (R-03 194) | 196 (base 193, +3 within 9.65) (R-03 193) | 0.0001 (base 0.0001) |
| agent-lane@1280x720 | 2 (base 2) | 3 (base 3) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 141 (base 139, +2 within 6.95) (R-03 139) | 0.0002 (base 0.0002) |
| back-to-list@1440x900 | 4 (no base) | 4 (no base) | 0 (no base) | 1 (no base) | 1 (no base) | 1 (no base) | 164 (no base) | 142 (no base) | 0.0047 (no base) |
| back-to-list@1280x720 | 4 (no base) | 4 (no base) | 0 (no base) | 1 (no base) | 1 (no base) | 1 (no base) | 142 (no base) | 141.5 (no base) | 0.0074 (no base) |
| embed-session@1440x900 | 0 (base 0) | 1 (base 1) | 0 (base 0) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 213 (base 210, +3 within 10.5) (R-03 210) | 213 (base 210, +3 within 10.5) (R-03 210) | 0 (base 0) |
| embed-session@1280x720 | 0 (base 0) | 1 (base 1) | 0 (base 0) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 190 (base 187, +3 within 9.35) (R-03 187) | 190 (base 187, +3 within 9.35) (R-03 187) | 0 (base 0) |
| failing-check@1440x900 | 1 (base 1) | 2 (base 2) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 196 (base 193, +3 within 9.65) (R-03 193) | 169 (base 166, +3 within 8.3) (R-03 167.5) | 0.0001 (base 0.0001) |
| failing-check@1280x720 | 2 (base 2) | 3 (base 3) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 2 (base 2) | 158 (base 155, +3 within 7.75) (R-03 155) | 142 (base 139, +3 within 6.95) | 0.0002 (base 0.0002) |
| find-session-by-search@1440x900 | 2 (base 2) | 2 (base 2) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 124 (base 120.5, +3.5 within 6.03) | 0.0047 (base 0.0047) |
| find-session-by-search@1280x720 | 2 (base 2) | 2 (base 2) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 124 (base 120.5, +3.5 within 6.03) | 0.0074 (base 0.0074) |
| slice-kpi-averages@1440x900 | 1 (base 1) | 2 (base 2) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 142 (base 139, +3 within 6.95) | 0.0001 (base 0.0001) |
| slice-kpi-averages@1280x720 | 1 (base 1) | 2 (base 2) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 142 (base 139, +3 within 6.95) | 0.0002 (base 0.0002) |

## What moved since R-03 (R-03/round.json)

- run agent-lane on B 1024x768 dark: new
- run agent-lane on B 1024x768 light: new
- run agent-lane on B 1280x720 dark: new
- run agent-lane on B 1280x720 light: new
- run agent-lane on B 1440x900 dark: new
- run agent-lane on B 1440x900 light: new
- run agent-lane on B 1920x1080 dark: new
- run agent-lane on B 1920x1080 light: new
- run agent-lane on B 390x844 dark: new
- run agent-lane on B 390x844 light: new
- run back-to-list 1024x768 dark: new
- run back-to-list 1024x768 light: new
- run back-to-list 1280x720 dark: new
- run back-to-list 1280x720 light: new
- run back-to-list 1440x900 dark: new
- run back-to-list 1440x900 light: new
- run back-to-list 1920x1080 dark: new
- run back-to-list 1920x1080 light: new
- run back-to-list 390x844 dark: new
- run back-to-list 390x844 light: new
- run embed-session 1280x720 dark: clean yes to no, problems 0 to 1
- run embed-session 1280x720 light: clean yes to no, problems 0 to 1
- run embed-session 1440x900 dark: clean yes to no, problems 0 to 1
- run embed-session 1440x900 light: clean yes to no, problems 0 to 1
- run embed-session 1920x1080 dark: clean yes to no, problems 0 to 1
- run embed-session 1920x1080 light: clean yes to no, problems 0 to 1
- run failing-check on B 1024x768 dark: new
- run failing-check on B 1024x768 light: new
- run failing-check on B 1280x720 dark: new
- run failing-check on B 1280x720 light: new
- run failing-check on B 1440x900 dark: new
- run failing-check on B 1440x900 light: new
- run failing-check on B 1920x1080 dark: new
- run failing-check on B 1920x1080 light: new
- run failing-check on B 390x844 dark: new
- run failing-check on B 390x844 light: new
- metric agent-lane@1280x720 reading_load.median: 139 to 141
- metric agent-lane@1440x900 reading_load.max: 194 to 197
- metric agent-lane@1440x900 reading_load.median: 193 to 196
- metric embed-session@1280x720 reading_load.max: 187 to 190
- metric embed-session@1280x720 reading_load.median: 187 to 190
- metric embed-session@1440x900 reading_load.max: 210 to 213
- metric embed-session@1440x900 reading_load.median: 210 to 213
- metric failing-check@1280x720 reading_load.max: 155 to 158
- metric failing-check@1440x900 reading_load.max: 193 to 196
- metric failing-check@1440x900 reading_load.median: 167.5 to 169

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
| agent-lane@1280x720 | reading_load.max | 142 | 192 | worse beyond tolerance |
| agent-lane@1280x720 | reading_load.median | 141 | 185.5 | worse beyond tolerance |
| failing-check@1280x720 | screen_only.actions | 2 | 1 | better beyond tolerance |
| failing-check@1280x720 | screen_only.looks | 3 | 2 | better beyond tolerance |
| failing-check@1280x720 | glance_cost.p95 | 2 | 1 | better beyond tolerance |
| failing-check@1280x720 | reading_load.max | 158 | 180 | worse beyond tolerance |
| failing-check@1280x720 | reading_load.median | 142 | 161 | worse beyond tolerance |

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

Frames after the session opens, first gating viewport, light theme:

- agent-lane: A ![](shots/decision-a-agent-lane.jpg) B ![](shots/decision-b-agent-lane.jpg)
- failing-check: A ![](shots/decision-a-failing-check.jpg) B ![](shots/decision-b-failing-check.jpg)

## Worst moments

- back-to-list 1440x900 dark, completion: 0 problem(s), the run does not complete. ![](shots/back-to-list-1440x900-dark-04.jpg)
- back-to-list 1280x720 dark, completion: 0 problem(s), the run does not complete. ![](shots/back-to-list-1280x720-dark-04.jpg)
- back-to-list 1920x1080 dark, completion: 0 problem(s), the run does not complete (measured only). ![](shots/back-to-list-1920x1080-dark-04.jpg)
- back-to-list 1024x768 dark, completion: 0 problem(s), the run does not complete (measured only). ![](shots/back-to-list-1024x768-dark-04.jpg)
- back-to-list 390x844 dark, completion: 0 problem(s), the run does not complete (measured only). ![](shots/back-to-list-390x844-dark-04.jpg)
- embed-session 1440x900 dark, start: 1 problem(s). ![](shots/embed-session-1440x900-dark-00-full.jpg)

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
- slice-kpi-averages 1440x900 dark: ![](shots/slice-kpi-averages-1440x900-dark-02.jpg)
- slice-kpi-averages 1440x900 light: ![](shots/slice-kpi-averages-1440x900-light-02.jpg)

Contact sheets: ![light](shots/contact-light.jpg) ![dark](shots/contact-dark.jpg)

## Findings

As of this report; the review agents file theirs after it.

- UXF-001 S1 closed: The event filter chips carry aria-pressed on role radio
- UXF-002 S2 closed: The timeline is an image that holds buttons
- UXF-003 S2 closed: Muted notes fall below 4.5:1 contrast
- UXF-004 S2 closed: A tile note is cut off with no way to read it whole
- UXF-005 S2 closed: The embed page jumps while it loads
- UXF-006 S2 closed: With a search, the figures and the heading still count every session in the slice
- UXF-007 S2 closed: The lane label hides its cost on a narrow screen and prints it at 11 px elsewhere
- UXF-008 S3 closed: The timeline answers the pointer only; Space on a lane scrolls the page away
- UXF-009 S3 closed: One figure has two names across the pages, and some labels are raw or wrongly plural
- UXF-010 S2 open: Back to the list forgets the search
- UXF-011 S3 closed: On a narrow screen the event log cuts two cells and its cost column with no way to read them
- UXF-012 S3 closed: A check's status is a bare count, "Unknown · 1 (1 possible)", that says neither what was counted nor what unknown means
- UXF-013 S3 open: At 1280x720 the failing check is below the fold after opening the session
- UXF-014 S3 closed: The details of a timeline mark show on mouse hover only
- UXF-015 S3 closed: The tile trend marks carry no period or scale, and at 24 h they push two tile labels onto two lines
- UXF-016 S3 open: On a narrow screen the search box moves down while the user types in it
- UXF-017 S3 closed: The Agents table's "Active 20 min" stands beside "Agent working time 1 min" with no word that tells the two durations apart
- UXF-018 S3 open: On the embed page the timeline's last time label reaches the card border at 1440x900 and crosses it at 1280x720
- UXF-019 S3 open: On a phone the lane of the chosen agent is only partly in view after the session opens
