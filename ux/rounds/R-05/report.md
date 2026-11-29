# R-05 report

Date 2026-11-29. App at commit 7e9c076 with uncommitted changes in ui/ or ux/. Fixtures: ui/fixtures (synthetic). Written by ux/round.sh. Raw run files: `raw/`.

## Levels

- This report: L2 layout contract and axe-core at every moment, L3 screen-only user, on every scenario, viewport and theme.
- Outside it: L1 unit tests and the gates run in `task check:app` (the keyboard half of gate 5 too); L7, the two review agents, write review-heuristics.md and review-report.md after this report.
- Not run: L0 (the UI has no guidance cue), L4 and L5 (paid levels), L6 and L8 (people).
- So: no survey, no recordings of people, no probe misses. Each run's recording is its screenshots and the bot's log in round.json and raw/.

## Gates at the gating viewports

- 28 of 28 runs complete: the target in view and right.
- 8 of 28 runs are clean: no layout or axe problem at any moment.

End glance is where the target was at the end (1 in view); scrolls are the scroll actions the bot needed on the way.

| scenario | viewport | theme | end glance | scrolls | right | distinct problems |
|---|---|---|---|---|---|---|
| agent-lane | 1440x900 | dark | 1 | 0 | yes | 2 |
| agent-lane | 1440x900 | light | 1 | 0 | yes | 2 |
| agent-lane | 1280x720 | dark | 1 | 0 | yes | 2 |
| agent-lane | 1280x720 | light | 1 | 0 | yes | 2 |
| back-to-list | 1440x900 | dark | 1 | 0 | yes | 2 |
| back-to-list | 1440x900 | light | 1 | 0 | yes | 2 |
| back-to-list | 1280x720 | dark | 1 | 0 | yes | 2 |
| back-to-list | 1280x720 | light | 1 | 0 | yes | 2 |
| embed-session | 1440x900 | dark | 1 | 0 | yes | 2 |
| embed-session | 1440x900 | light | 1 | 0 | yes | 2 |
| embed-session | 1280x720 | dark | 1 | 0 | yes | 2 |
| embed-session | 1280x720 | light | 1 | 0 | yes | 2 |
| failing-check | 1440x900 | dark | 1 | 0 | yes | 2 |
| failing-check | 1440x900 | light | 1 | 0 | yes | 2 |
| failing-check | 1280x720 | dark | 1 | 1 | yes | 2 |
| failing-check | 1280x720 | light | 1 | 1 | yes | 2 |
| find-session-by-search | 1440x900 | dark | 1 | 0 | yes | 0 |
| find-session-by-search | 1440x900 | light | 1 | 0 | yes | 0 |
| find-session-by-search | 1280x720 | dark | 1 | 0 | yes | 0 |
| find-session-by-search | 1280x720 | light | 1 | 0 | yes | 0 |
| refused-call | 1440x900 | dark | 1 | 2 | yes | 2 |
| refused-call | 1440x900 | light | 1 | 2 | yes | 2 |
| refused-call | 1280x720 | dark | 1 | 2 | yes | 2 |
| refused-call | 1280x720 | light | 1 | 2 | yes | 2 |
| slice-kpi-averages | 1440x900 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1440x900 | light | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1280x720 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1280x720 | light | 1 | 0 | yes | 0 |

## Measured-only viewports (not gated)

- 40 of 42 runs complete.
- 12 of 42 runs are clean.

| scenario | viewport | theme | end glance | scrolls | right | distinct problems |
|---|---|---|---|---|---|---|
| agent-lane | 1920x1080 | dark | 1 | 0 | yes | 2 |
| agent-lane | 1920x1080 | light | 1 | 0 | yes | 2 |
| agent-lane | 1024x768 | dark | 1 | 0 | yes | 2 |
| agent-lane | 1024x768 | light | 1 | 0 | yes | 2 |
| agent-lane | 390x844 | dark | 1 | 1 | yes | 2 |
| agent-lane | 390x844 | light | 1 | 1 | yes | 2 |
| back-to-list | 1920x1080 | dark | 1 | 0 | yes | 2 |
| back-to-list | 1920x1080 | light | 1 | 0 | yes | 2 |
| back-to-list | 1024x768 | dark | 1 | 0 | yes | 2 |
| back-to-list | 1024x768 | light | 1 | 0 | yes | 2 |
| back-to-list | 390x844 | dark | 1 | 0 | yes | 2 |
| back-to-list | 390x844 | light | 1 | 0 | yes | 2 |
| embed-session | 1920x1080 | dark | 1 | 0 | yes | 2 |
| embed-session | 1920x1080 | light | 1 | 0 | yes | 2 |
| embed-session | 1024x768 | dark | 1 | 0 | yes | 2 |
| embed-session | 1024x768 | light | 1 | 0 | yes | 2 |
| embed-session | 390x844 | dark | 1 | 0 | yes | 2 |
| embed-session | 390x844 | light | 1 | 0 | yes | 2 |
| failing-check | 1920x1080 | dark | 1 | 0 | yes | 2 |
| failing-check | 1920x1080 | light | 1 | 0 | yes | 2 |
| failing-check | 1024x768 | dark | 1 | 1 | yes | 2 |
| failing-check | 1024x768 | light | 1 | 1 | yes | 2 |
| failing-check | 390x844 | dark | 1 | 1 | yes | 2 |
| failing-check | 390x844 | light | 1 | 1 | yes | 2 |
| find-session-by-search | 1920x1080 | dark | 1 | 0 | yes | 0 |
| find-session-by-search | 1920x1080 | light | 1 | 0 | yes | 0 |
| find-session-by-search | 1024x768 | dark | 1 | 0 | yes | 0 |
| find-session-by-search | 1024x768 | light | 1 | 0 | yes | 0 |
| find-session-by-search | 390x844 | dark | 1 | 0 | yes | 0 |
| find-session-by-search | 390x844 | light | 1 | 0 | yes | 0 |
| refused-call | 1920x1080 | dark | 1 | 2 | yes | 2 |
| refused-call | 1920x1080 | light | 1 | 2 | yes | 2 |
| refused-call | 1024x768 | dark | 1 | 2 | yes | 2 |
| refused-call | 1024x768 | light | 1 | 2 | yes | 2 |
| refused-call | 390x844 | dark | 1 | 3 | no | 2 |
| refused-call | 390x844 | light | 1 | 3 | no | 2 |
| slice-kpi-averages | 1920x1080 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1920x1080 | light | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1024x768 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 1024x768 | light | 1 | 0 | yes | 0 |
| slice-kpi-averages | 390x844 | dark | 1 | 0 | yes | 0 |
| slice-kpi-averages | 390x844 | light | 1 | 0 | yes | 0 |

## Problems seen

- svg text runs past its svg vertically: text.axis-title "Running cost" (50: agent-lane 1024x768 dark (measured), agent-lane 1024x768 light (measured), agent-lane 1280x720 dark, agent-lane 1280x720 light, agent-lane 1440x900 dark, agent-lane 1440x900 light, agent-lane 1920x1080 dark (measured), agent-lane 1920x1080 light (measured), agent-lane 390x844 dark (measured), agent-lane 390x844 light (measured), back-to-list 1024x768 dark (measured), back-to-list 1024x768 light (measured), back-to-list 1280x720 dark, back-to-list 1280x720 light, back-to-list 1440x900 dark, back-to-list 1440x900 light, back-to-list 1920x1080 dark (measured), back-to-list 1920x1080 light (measured), back-to-list 390x844 dark (measured), back-to-list 390x844 light (measured), embed-session 1024x768 dark (measured), embed-session 1024x768 light (measured), embed-session 1280x720 dark, embed-session 1280x720 light, embed-session 1440x900 dark, embed-session 1440x900 light, embed-session 1920x1080 dark (measured), embed-session 1920x1080 light (measured), embed-session 390x844 dark (measured), embed-session 390x844 light (measured), failing-check 1024x768 dark (measured), failing-check 1024x768 light (measured), failing-check 1280x720 dark, failing-check 1280x720 light, failing-check 1440x900 dark, failing-check 1440x900 light, failing-check 1920x1080 dark (measured), failing-check 1920x1080 light (measured), failing-check 390x844 dark (measured), failing-check 390x844 light (measured), refused-call 1024x768 dark (measured), refused-call 1024x768 light (measured), refused-call 1280x720 dark, refused-call 1280x720 light, refused-call 1440x900 dark, refused-call 1440x900 light, refused-call 1920x1080 dark (measured), refused-call 1920x1080 light (measured), refused-call 390x844 dark (measured), refused-call 390x844 light (measured))
- svg text runs past its svg vertically: text.cost-label "$0.55" (40: agent-lane 1024x768 dark (measured), agent-lane 1024x768 light (measured), agent-lane 1280x720 dark, agent-lane 1280x720 light, agent-lane 1440x900 dark, agent-lane 1440x900 light, agent-lane 1920x1080 dark (measured), agent-lane 1920x1080 light (measured), agent-lane 390x844 dark (measured), agent-lane 390x844 light (measured), embed-session 1024x768 dark (measured), embed-session 1024x768 light (measured), embed-session 1280x720 dark, embed-session 1280x720 light, embed-session 1440x900 dark, embed-session 1440x900 light, embed-session 1920x1080 dark (measured), embed-session 1920x1080 light (measured), embed-session 390x844 dark (measured), embed-session 390x844 light (measured), failing-check 1024x768 dark (measured), failing-check 1024x768 light (measured), failing-check 1280x720 dark, failing-check 1280x720 light, failing-check 1440x900 dark, failing-check 1440x900 light, failing-check 1920x1080 dark (measured), failing-check 1920x1080 light (measured), failing-check 390x844 dark (measured), failing-check 390x844 light (measured), refused-call 1024x768 dark (measured), refused-call 1024x768 light (measured), refused-call 1280x720 dark, refused-call 1280x720 light, refused-call 1440x900 dark, refused-call 1440x900 light, refused-call 1920x1080 dark (measured), refused-call 1920x1080 light (measured), refused-call 390x844 dark (measured), refused-call 390x844 light (measured))
- svg text runs past its svg vertically: text.cost-label "$0.38" (10: back-to-list 1024x768 dark (measured), back-to-list 1024x768 light (measured), back-to-list 1280x720 dark, back-to-list 1280x720 light, back-to-list 1440x900 dark, back-to-list 1440x900 light, back-to-list 1920x1080 dark (measured), back-to-list 1920x1080 light (measured), back-to-list 390x844 dark (measured), back-to-list 390x844 light (measured))

## Metrics, light theme (lower is better)

Each cell: the value; the baseline of `ux/baseline.json` with the difference and whether it is within the tolerance, beyond it, or better (to be taken into the baseline); the value of R-04/round-after.json (marked R-04) where it differs.

| scenario | screen_only.actions | screen_only.looks | screen_only.steers | screen_only.time_to_act_steps.max | glance_cost.median | glance_cost.p95 | reading_load.max | reading_load.median | layout_shift.score |
|---|---|---|---|---|---|---|---|---|---|
| agent-lane@1440x900 | 2 (base 2) | 3 (base 3) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 197 (base 194, +3 within 9.7) | 196 (base 193, +3 within 9.65) | 0.0001 (base 0.0001) |
| agent-lane@1280x720 | 2 (base 2) | 3 (base 3) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 141 (base 139, +2 within 6.95) | 0.0002 (base 0.0002) |
| back-to-list@1440x900 | 4 (base 4) | 4 (base 4) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 164 (base 164) | 124 (base 124) | 0.0051 (base 0.0051) |
| back-to-list@1280x720 | 4 (base 4) | 4 (base 4) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 142) | 123.5 (base 123.5) | 0.0081 (base 0.0081) |
| embed-session@1440x900 | 0 (base 0) | 1 (base 1) | 0 (base 0) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 213 (base 210, +3 within 10.5) | 213 (base 210, +3 within 10.5) | 0 (base 0) |
| embed-session@1280x720 | 0 (base 0) | 1 (base 1) | 0 (base 0) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 190 (base 187, +3 within 9.35) | 190 (base 187, +3 within 9.35) | 0 (base 0) |
| failing-check@1440x900 | 1 (base 1) | 2 (base 2) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 196 (base 193, +3 within 9.65) | 169 (base 166, +3 within 8.3) | 0.0001 (base 0.0001) |
| failing-check@1280x720 | 2 (base 2) | 3 (base 3) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 2 (base 2) | 158 (base 155, +3 within 7.75) | 142 (base 139, +3 within 6.95) | 0.0002 (base 0.0002) |
| find-session-by-search@1440x900 | 2 (base 2) | 2 (base 2) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 124 (base 120.5, +3.5 within 6.03) | 0.0051 (base 0.0047, +0.0004 within 0.01) |
| find-session-by-search@1280x720 | 2 (base 2) | 2 (base 2) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 124 (base 120.5, +3.5 within 6.03) | 0.0081 (base 0.0074, +0.0007 within 0.01) |
| refused-call@1440x900 | 4 (no base) | 5 (no base) | 0 (no base) | 2 (no base) | 1 (no base) | 3 (no base) | 204 (no base) | 201 (no base) | 0.0001 (no base) |
| refused-call@1280x720 | 4 (no base) | 5 (no base) | 0 (no base) | 2 (no base) | 1 (no base) | 3 (no base) | 169 (no base) | 159 (no base) | 0.0002 (no base) |
| slice-kpi-averages@1440x900 | 1 (base 1) | 2 (base 2) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 142 (base 139, +3 within 6.95) | 0.0001 (base 0.0001) |
| slice-kpi-averages@1280x720 | 1 (base 1) | 2 (base 2) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 1 (base 1) | 142 (base 139, +3 within 6.95) | 142 (base 139, +3 within 6.95) | 0.0002 (base 0.0002) |

## What moved since R-04/round-after.json

- run agent-lane 1024x768 dark: clean yes to no, problems 0 to 2
- run agent-lane 1024x768 light: clean yes to no, problems 0 to 2
- run agent-lane 1280x720 dark: clean yes to no, problems 0 to 2
- run agent-lane 1280x720 light: clean yes to no, problems 0 to 2
- run agent-lane 1440x900 dark: clean yes to no, problems 0 to 2
- run agent-lane 1440x900 light: clean yes to no, problems 0 to 2
- run agent-lane 1920x1080 dark: clean yes to no, problems 0 to 2
- run agent-lane 1920x1080 light: clean yes to no, problems 0 to 2
- run agent-lane 390x844 dark: clean yes to no, problems 0 to 2
- run agent-lane 390x844 light: clean yes to no, problems 0 to 2
- run agent-lane on B 1024x768 dark: clean yes to no, problems 0 to 2
- run agent-lane on B 1024x768 light: clean yes to no, problems 0 to 2
- run agent-lane on B 1280x720 dark: clean yes to no, problems 0 to 2
- run agent-lane on B 1280x720 light: clean yes to no, problems 0 to 2
- run agent-lane on B 1440x900 dark: clean yes to no, problems 0 to 2
- run agent-lane on B 1440x900 light: clean yes to no, problems 0 to 2
- run agent-lane on B 1920x1080 dark: clean yes to no, problems 0 to 2
- run agent-lane on B 1920x1080 light: clean yes to no, problems 0 to 2
- run agent-lane on B 390x844 dark: clean yes to no, problems 0 to 2
- run agent-lane on B 390x844 light: clean yes to no, problems 0 to 2
- run back-to-list 1024x768 dark: clean yes to no, problems 0 to 2
- run back-to-list 1024x768 light: clean yes to no, problems 0 to 2
- run back-to-list 1280x720 dark: clean yes to no, problems 0 to 2
- run back-to-list 1280x720 light: clean yes to no, problems 0 to 2
- run back-to-list 1440x900 dark: clean yes to no, problems 0 to 2
- run back-to-list 1440x900 light: clean yes to no, problems 0 to 2
- run back-to-list 1920x1080 dark: clean yes to no, problems 0 to 2
- run back-to-list 1920x1080 light: clean yes to no, problems 0 to 2
- run back-to-list 390x844 dark: clean yes to no, problems 0 to 2
- run back-to-list 390x844 light: clean yes to no, problems 0 to 2
- run embed-session 1024x768 dark: clean yes to no, problems 0 to 2
- run embed-session 1024x768 light: clean yes to no, problems 0 to 2
- run embed-session 1280x720 dark: clean yes to no, problems 0 to 2
- run embed-session 1280x720 light: clean yes to no, problems 0 to 2
- run embed-session 1440x900 dark: clean yes to no, problems 0 to 2
- run embed-session 1440x900 light: clean yes to no, problems 0 to 2
- run embed-session 1920x1080 dark: clean yes to no, problems 0 to 2
- run embed-session 1920x1080 light: clean yes to no, problems 0 to 2
- run embed-session 390x844 dark: clean yes to no, problems 0 to 2
- run embed-session 390x844 light: clean yes to no, problems 0 to 2
- run failing-check 1024x768 dark: clean yes to no, problems 0 to 2
- run failing-check 1024x768 light: clean yes to no, problems 0 to 2
- run failing-check 1280x720 dark: clean yes to no, problems 0 to 2
- run failing-check 1280x720 light: clean yes to no, problems 0 to 2
- run failing-check 1440x900 dark: clean yes to no, problems 0 to 2
- run failing-check 1440x900 light: clean yes to no, problems 0 to 2
- run failing-check 1920x1080 dark: clean yes to no, problems 0 to 2
- run failing-check 1920x1080 light: clean yes to no, problems 0 to 2
- run failing-check 390x844 dark: clean yes to no, problems 0 to 2
- run failing-check 390x844 light: clean yes to no, problems 0 to 2
- run failing-check on B 1024x768 dark: clean yes to no, problems 0 to 2
- run failing-check on B 1024x768 light: clean yes to no, problems 0 to 2
- run failing-check on B 1280x720 dark: clean yes to no, problems 0 to 2
- run failing-check on B 1280x720 light: clean yes to no, problems 0 to 2
- run failing-check on B 1440x900 dark: clean yes to no, problems 0 to 2
- run failing-check on B 1440x900 light: clean yes to no, problems 0 to 2
- run failing-check on B 1920x1080 dark: clean yes to no, problems 0 to 2
- run failing-check on B 1920x1080 light: clean yes to no, problems 0 to 2
- run failing-check on B 390x844 dark: clean yes to no, problems 0 to 2
- run failing-check on B 390x844 light: clean yes to no, problems 0 to 2
- run refused-call 1024x768 dark: new
- run refused-call 1024x768 light: new
- run refused-call 1280x720 dark: new
- run refused-call 1280x720 light: new
- run refused-call 1440x900 dark: new
- run refused-call 1440x900 light: new
- run refused-call 1920x1080 dark: new
- run refused-call 1920x1080 light: new
- run refused-call 390x844 dark: new
- run refused-call 390x844 light: new

## Decision R-03-D1: A against B (UXF-013)

B: with a found check, the Agents and Checks row stands above the timeline on the session page; built behind the address parameter `layout=b`. A is the default.

- B at the gating viewports: 8 of 8 runs complete, 0 of 8 clean.
- B at the measured-only viewports: 12 of 12 complete, 0 of 12 clean.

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

- svg text runs past its svg vertically: text.axis-title "Running cost" (20: agent-lane 1024x768 dark (measured), agent-lane 1024x768 light (measured), agent-lane 1280x720 dark, agent-lane 1280x720 light, agent-lane 1440x900 dark, agent-lane 1440x900 light, agent-lane 1920x1080 dark (measured), agent-lane 1920x1080 light (measured), agent-lane 390x844 dark (measured), agent-lane 390x844 light (measured), failing-check 1024x768 dark (measured), failing-check 1024x768 light (measured), failing-check 1280x720 dark, failing-check 1280x720 light, failing-check 1440x900 dark, failing-check 1440x900 light, failing-check 1920x1080 dark (measured), failing-check 1920x1080 light (measured), failing-check 390x844 dark (measured), failing-check 390x844 light (measured))
- svg text runs past its svg vertically: text.cost-label "$0.55" (20: agent-lane 1024x768 dark (measured), agent-lane 1024x768 light (measured), agent-lane 1280x720 dark, agent-lane 1280x720 light, agent-lane 1440x900 dark, agent-lane 1440x900 light, agent-lane 1920x1080 dark (measured), agent-lane 1920x1080 light (measured), agent-lane 390x844 dark (measured), agent-lane 390x844 light (measured), failing-check 1024x768 dark (measured), failing-check 1024x768 light (measured), failing-check 1280x720 dark, failing-check 1280x720 light, failing-check 1440x900 dark, failing-check 1440x900 light, failing-check 1920x1080 dark (measured), failing-check 1920x1080 light (measured), failing-check 390x844 dark (measured), failing-check 390x844 light (measured))

B at the measured-only viewports:

| scenario | viewport | theme | end glance | scrolls | right | distinct problems |
|---|---|---|---|---|---|---|
| agent-lane on B | 1920x1080 | dark | 1 | 0 | yes | 2 |
| agent-lane on B | 1920x1080 | light | 1 | 0 | yes | 2 |
| agent-lane on B | 1024x768 | dark | 1 | 1 | yes | 2 |
| agent-lane on B | 1024x768 | light | 1 | 1 | yes | 2 |
| agent-lane on B | 390x844 | dark | 1 | 1 | yes | 2 |
| agent-lane on B | 390x844 | light | 1 | 1 | yes | 2 |
| failing-check on B | 1920x1080 | dark | 1 | 0 | yes | 2 |
| failing-check on B | 1920x1080 | light | 1 | 0 | yes | 2 |
| failing-check on B | 1024x768 | dark | 1 | 0 | yes | 2 |
| failing-check on B | 1024x768 | light | 1 | 0 | yes | 2 |
| failing-check on B | 390x844 | dark | 1 | 1 | yes | 2 |
| failing-check on B | 390x844 | light | 1 | 1 | yes | 2 |

Frames after the session opens, every gating viewport, light theme:

- agent-lane 1440x900: A ![](shots/decision-a-agent-lane-1440x900.jpg) B ![](shots/decision-b-agent-lane-1440x900.jpg)
- agent-lane 1280x720: A ![](shots/decision-a-agent-lane-1280x720.jpg) B ![](shots/decision-b-agent-lane-1280x720.jpg)
- failing-check 1440x900: A ![](shots/decision-a-failing-check-1440x900.jpg) B ![](shots/decision-b-failing-check-1440x900.jpg)
- failing-check 1280x720: A ![](shots/decision-a-failing-check-1280x720.jpg) B ![](shots/decision-b-failing-check-1280x720.jpg)

## Worst moments

- refused-call 390x844 dark, completion: 2 problem(s), the run does not complete (measured only). ![](shots/refused-call-390x844-dark-06-full.jpg)
- agent-lane 1440x900 dark, after the row of Port the store: 2 problem(s). ![](shots/agent-lane-1440x900-dark-01-full.jpg)
- agent-lane 1280x720 dark, after the row of Port the store: 2 problem(s). ![](shots/agent-lane-1280x720-dark-01-full.jpg)
- agent-lane on B 1440x900 dark, after the row of Port the store: 2 problem(s). ![](shots/agent-lane+B-1440x900-dark-01-full.jpg)
- agent-lane on B 1280x720 dark, after the row of Port the store: 2 problem(s). ![](shots/agent-lane+B-1280x720-dark-01-full.jpg)
- back-to-list 1440x900 dark, after the row of Fix the planner: 2 problem(s). ![](shots/back-to-list-1440x900-dark-02-full.jpg)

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
- refused-call 1440x900 dark: ![](shots/refused-call-1440x900-dark-05.jpg)
- refused-call 1440x900 light: ![](shots/refused-call-1440x900-light-05.jpg)
- slice-kpi-averages 1440x900 dark: ![](shots/slice-kpi-averages-1440x900-dark-02.jpg)
- slice-kpi-averages 1440x900 light: ![](shots/slice-kpi-averages-1440x900-light-02.jpg)

Contact sheets: ![light](shots/contact-light.jpg) ![dark](shots/contact-dark.jpg)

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
- UXF-019 S3 open, found on A: On a phone the lane of the chosen agent is only partly in view after the session opens
- UXF-020 S3 closed, found on A: On the session page of Fix the planner the timeline's last time label runs past its plot, and at 390x844 it is cut at the card's edge
- UXF-021 S3 open, found on B: On version B the lanes of the timeline are below the fold at 1280x720, 1024x768 and 390x844, so choosing an agent takes one more scroll
- UXF-022 S3 open, found on A: Back on the list, the keyboard starts again at the top of the page, not at the session the user left
- UXF-023 S3 closed, found on both: At 1024x768 the Agents table breaks the model name over three lines and the agent name over two
- UXF-024 S3 open, found on both: A session that starts and ends in the same minute shows its time as a range from a time to the same time
