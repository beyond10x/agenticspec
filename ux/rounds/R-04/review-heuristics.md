# R-04 heuristic review

6 pass, 8 partial, 1 fail

One heuristic is not observed: 8.

Inputs: shots/ (both contact sheets, the completion frames and the four decision frames), every
frame of the 80 runs in target/ux/measure/R-04/shots/ (the frames cited here are copied into
shots/), each run file in raw/ (moments, problems, metrics, log, completion), the six scenario
cards, ux/adapter.json, ux/findings/ (UXF-001 to UXF-019) and the app source in ui/app/src as it
stands in the worktree, B included. The review did not read report.md, round.json or any other
review, triage or decision file of R-04. No people took part, and no recording exists: a run file
and its moment label stand in for "recording file and second". Extra evidence comes from a
Playwright probe on the fixtures harness (scratch spec under target/ux-r04/probe/). Its shots are
shots/review-*.png.

What the runs show: 70 of 80 runs end right. The 10 that do not are all back-to-list runs: the
link back drops the search and the slice (UXF-010, still open). Those 10 also report one problem
each, the last tick label of Fix the planner running past its plot (UXF-020). The six embed runs
at 1280x720 and wider report the tick of UXF-018. Version B differs from A only at 1280x720,
1024x768 and 390x844, on both decision scenarios, in opposite directions.

## 1. Heuristics

Verdicts are for the shipped default A unless the row names B. § 3 sets A beside B.

| # | heuristic | verdict | evidence |
|---|---|---|---|
| 1 | One next thing | partial | The session page names one next action, "Click an agent to focus it" (shots/decision-a-failing-check.jpg). On A at 1280x720, failing-check opens with the found check below the fold, and nothing in view points to it (shots/failing-check-1280x720-light-01.jpg; raw/failing-check-1280x720-light.json, "look the target: 2", "scroll 51.65625"; UXF-013). On B the same happens to agent-lane: at 1280x720 the lanes are below the fold (shots/agent-lane+B-1280x720-light-01.jpg; UXF-021). The overview has one obvious action, the search box (shots/find-session-by-search-1440x900-light-02.jpg). |
| 2 | State in words | pass | A check's state is said in words beside its mark: "Found · 1 match", "Not certain · 1 possible match", "Passed" (shots/decision-a-failing-check.jpg). A chosen agent changes the hint to "Click the agent again to show all" and adds the chip "Sub-agent 1 only ✕" to Events (shots/review-agent-row-b-1280x720.png). Exception: the chosen Agents row is shown by its background only, and it has no role or aria state (probe; ui/app/src/components/AgentTable.vue lines 25-34). The words stand elsewhere on the page. |
| 3 | Nothing required hidden | partial | A: after opening the session, the found check is below the fold at 1280x720, 1024x768 and 390x844: scroll 52, 140 and 450 px (raw/failing-check-1280x720-light.json, raw/failing-check-1024x768-light.json, raw/failing-check-390x844-light.json; UXF-013). On a phone the lane is partly hidden (raw/agent-lane-390x844-light.json, scroll 46; UXF-019). B: the lanes are below the fold at 1280x720, 1024x768 and 390x844 (UXF-021). On the session of Fix the planner the last tick reads "11:00" at 390x844, its end cut off (shots/review-planner-timeline-390x844.png; UXF-020). |
| 4 | Stable layout | partial | At 390x844 the heading wraps while the user types a search, and the search box moves down: layout_shift.score 0.028 on raw/find-session-by-search-390x844-light.json and raw/back-to-list-390x844-light.json (UXF-016, open). Every other run stays at 0.0087 or less (raw/*.json). B moves nothing while the page is used: its order is chosen once the page has loaded (ui/app/src/session.ts lines 205-218, checks are not reloaded live). |
| 5 | Provenance of every value | partial | Costs say "at API list price", and a search names its slice and its match in the heading, "1 session matching in the last 24 h" (shots/find-session-by-search-1440x900-light-02.jpg). On Fix the planner, "Agent working time 31 s · 100% of wall time" stands beside the Agents table, where the only agent's "Wall time" is 28 s (shots/back-to-list-1440x900-light-02-full.jpg). The user cannot tell how the agent worked longer than it ran. Not filed: the 31 s is the fixture row's working_seconds (ui/fixtures/sessions.json), and the review cannot tell a defect in the page from one in the fixture data. |
| 6 | Errors cheap | fail | A wrong match is not fixed in 2 actions. "← Sessions" returns to "/" with an empty search box and the 72 h slice, so the user types the search again and picks the slice again. back-to-list ends wrong on 10 of 10 runs (raw/back-to-list-1440x900-light.json, "completion" right false; shots/back-to-list-1440x900-light-04.jpg; UXF-010, open). The browser's Back button restores both in 1 action (shots/review-browser-back-1440x900.png), but the page offers the link. |
| 7 | Words the user can say | pass | Tile, column and check labels read out unchanged: "Waiting on a human", "Cache hit share", "Cache bust after idle", "Not certain · 1 possible match" (shots/decision-a-failing-check.jpg, shots/back-to-list-1440x900-light-04.jpg). |
| 8 | The counterpart's time respected | not observed | See § 4. |
| 9 | Keyboard and pointer parity | pass | From the session title, Tab reaches the lane buttons "Show only Main agent" and "Show only Sub-agent 1". Enter chooses the lane, aria-pressed becomes true, and the hint changes (probe; shots/review-lane-by-keyboard-1280x720.png). Agents rows take focus and answer Enter and Space (ui/app/src/components/AgentTable.vue lines 30-33). The back link is a link. |
| 10 | Recognition over recall | partial | After the link back, the user must recall the search word and the slice and enter them again (shots/back-to-list-1440x900-light-04.jpg; UXF-010). Elsewhere every option is in view: slices, event filters with counts, the legend (shots/review-agent-row-b-1280x720.png). B adds a second cost: the timeline stands in a different place from session to session. On Port the store it is below the Agents and Checks row (shots/decision-b-failing-check.jpg); on Fix the planner, which has no found check, it is above (shots/review-planner-b-1440x900.png). |
| 11 | Calm by default | pass | No banner, toast or motion in any frame. The only warm colour on the session page is the found check's mark and the cache-bust mark on the timeline (shots/contact-light.jpg, shots/contact-dark.jpg, shots/decision-a-failing-check.jpg). "Live" is a steady dot with its word. |
| 12 | One state vocabulary across the UI | partial | Small mixes, none of which cost time in a scenario: the fold label "19m" against "19 min" in the tile above it (shots/decision-a-failing-check.jpg); "wall" is the session's span in the header ("31 s wall") and each agent's span in the Agents table ("28 s"); the legend says "Operator or peer prompt" where Prompts by author and Events say "Operator session" (all on shots/back-to-list-1440x900-light-02-full.jpg). |
| 13 | A wrong cue recovered in one action | pass | The adapter has no guidance cue. Choosing the wrong agent is undone in one action: click it again, as the hint says ("Click the agent again to show all", shots/agent-lane-1280x720-light-03.jpg), or press ✕ on the chip "Sub-agent 1 only ✕" (shots/review-agent-row-b-1280x720.png). |
| 14 | Unmistakable end state | pass | agent-lane: the chosen lane is boxed, the others are dimmed and the hint changes (shots/agent-lane-1280x720-light-03.jpg). failing-check: "Found · 1 match" stands first (shots/failing-check+B-1280x720-light-02.jpg, shots/failing-check-1440x900-light-02.jpg). find-session-by-search: "1 session matching" with one row (shots/find-session-by-search-1440x900-light-02.jpg). The wrong end of back-to-list is plain to see, 3 sessions and 72 h; it is counted under 6. |
| 15 | Readable in every theme; key data at 14 px or more | partial | Both themes read in every frame (shots/contact-light.jpg, shots/contact-dark.jpg, shots/failing-check-1440x900-dark-02.jpg). The lane's cost "$0.07", which the agent-lane card asks for, is 12 px on the timeline (ui/app/src/components/Timeline.vue lines 510-511); the Agents table repeats it at 14 px. At 1024x768 the Agents table breaks "model-demo-large" over three lines (shots/failing-check-1024x768-light-03.jpg; UXF-023). At 390x844 the planner's last tick is cut (UXF-020). |
| 16 | Focus follows the work | partial | Opening a session moves focus to its title (probe: document.activeElement is the h1 after opening; ui/app/src/pages/SessionPage.vue lines 30-36). Back on the list, by the link or by the browser's Back, focus is on body: neither the search box nor the row just left has it (shots/review-browser-back-1440x900.png; UXF-022). |

## 2. Findings filed

| id | title | severity | class | sessions | cost |
|---|---|---|---|---|---|
| UXF-020 | On the session page of Fix the planner the timeline's last time label runs past its plot, and at 390x844 it is cut at the card's edge | S3 | layout | back-to-list, 10 of 10 runs (cut at 390x844, measured only) | not estimated |
| UXF-021 | On version B the lanes of the timeline are below the fold at 1280x720, 1024x768 and 390x844, so choosing an agent takes one more scroll | S3 | layout | agent-lane on B, 6 of 10 runs (1280x720 gating) | not estimated |
| UXF-022 | Back on the list, the keyboard starts again at the top of the page, not at the session the user left | S3 | affordance | back-to-list by keyboard (probe; not measured by the screen-only user) | not estimated |
| UXF-023 | At 1024x768 the Agents table breaks the model name over three lines and the agent name over two | S3 | layout | failing-check and agent-lane at 1024x768, A and B, 8 runs (measured only) | not estimated |

Open findings this round confirms, not filed again: UXF-010 (back-to-list ends wrong on 10 of 10
runs), UXF-013 (A, failing-check at 1280x720), UXF-016 (390x844 search shift, 0.028), UXF-018
(embed tick at 1280x720 and wider) and UXF-019 (A, agent-lane at 390x844).

## 3. Decision

Decision R-03-D1 (UXF-013), measured on failing-check and agent-lane at five viewports in both
themes. Taken over the whole UI, no heuristic's verdict differs between A and B: each is partial on
1 and 3, only for the opposite scenario. Per scenario, these verdicts differ:

| heuristic | scenario | A | B |
|---|---|---|---|
| 1 One next thing | failing-check | partial: found check below the fold at 1280x720 and 1024x768 (raw/failing-check-1280x720-light.json: 2 actions, glance_cost.p95 2; raw/failing-check-1024x768-light.json: 2, p95 3) | pass: in view on opening, 1 action, p95 1 (raw/failing-check+B-1280x720-light.json, raw/failing-check+B-1024x768-light.json; shots/decision-b-failing-check.jpg) |
| 1 One next thing | agent-lane | pass: lanes and hint in view on opening at every gating viewport (raw/agent-lane-1280x720-light.json: 2 actions, p95 1) | partial: lanes below the fold at 1280x720 and 1024x768 (raw/agent-lane+B-1280x720-light.json: 3 actions, p95 3; shots/agent-lane+B-1280x720-light-01.jpg; UXF-021) |
| 3 Nothing required hidden | failing-check | partial: scroll 52 / 140 / 450 px at 1280x720 / 1024x768 / 390x844 | partial at 390x844 only: scroll 100 px (raw/failing-check+B-390x844-light.json) |
| 3 Nothing required hidden | agent-lane | partial at 390x844 only: scroll 46 px (UXF-019) | partial: scroll 153 / 273 / 608 px at 1280x720 / 1024x768 / 390x844 (raw/agent-lane+B-390x844-light.json; shots/agent-lane+B-390x844-light-02.jpg) |
| 10 Recognition over recall | session page | the timeline stands in one place on every session | the timeline's place depends on whether a check found something (shots/decision-b-failing-check.jpg against shots/review-planner-b-1440x900.png) |

The rest of the measure is equal: 1440x900 and 1920x1080, layout_shift.score, heuristics 2, 9, 14
and 16. B puts more words in view at the first look on the session page at 1280x720 (reading_load.max 180 against 158 on failing-check, 192 against 142 on agent-lane). Over the three viewports where
they differ, both scenarios together take 13 actions on A and 13 on B. Summed glance_cost.p95 is
12 on A and 13 on B. At the gating viewport 1280x720, B saves one scroll on failing-check, an anchor
scenario, and adds one on agent-lane.

Decision: A, B moves the one scroll at 1280x720 from failing-check (2 to 1 actions) to agent-lane (2 to 3, glance_cost.p95 1 to 3), ties on actions over the three viewports where they differ (13 to 13), and puts the timeline in a different place on a session without a found check (shots/review-planner-b-1440x900.png).

## 4. Not observed

- 8 The counterpart's time respected: the dashboard is read-only, and no scenario has a second
  person who could wait on the user. Shown next round by a scenario where the user acts on behalf
  of someone else, for example copying a session link to send, or an embed host page that loads
  while its reader waits. Either one is measured for time to a usable state.
