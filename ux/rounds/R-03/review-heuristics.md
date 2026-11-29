# R-03 heuristic review

4 pass, 11 partial, 0 fail (1 heuristic not observed: 8).

Inputs: shots/ (both contact sheets and the twelve completion frames), the full-size frames of all
50 runs in target/ux/measure/shots/, each run's json (moments, problems, metrics, log), the five
scenario cards, ux/adapter.json, ux/findings/ and the app source in ui/app/src for the lines cited.
This review did not read the round's report.md or round.json. No people took part: no operator
notes, no survey. No rrweb recording exists, so a run json and its moment label stand in for
"recording file and second". All 50 runs end right and report no problem at any moment. No run
presses a key, hovers or goes back, so heuristics 6, 9 and 10 rest partly on the code. Code is cited at HEAD e67e964: during the review another session left uncommitted edits in SessionPage.vue, router.ts, CheckList.vue and legend.ts (the back link and the check status), which no run measured and this review does not judge. No extra
shots were taken.

## 1. Heuristics

| # | heuristic | verdict | evidence |
|---|---|---|---|
| 1 | One next thing | partial | The session page names one next action, "Click an agent to focus it" (ux/rounds/R-03/shots/failing-check-1440x900-light-02.jpg). The overview names none (target/ux/measure/shots/slice-kpi-averages-1280x720-light-01.jpg). The adapter has no guidance cue. Every gating run finds its target at glance 1, except failing-check at 1280x720, which needs glance 2 and a scroll (UXF-013, target/ux/measure/failing-check-1280x720-light.json, "look the target: 2", "scroll 51.65625"). |
| 2 | State in words | pass | Each check's state is a word beside its mark: "Found · 1", "Unknown · 1 (1 possible)", "Passed" (ux/rounds/R-03/shots/failing-check-1440x900-light-02.jpg). The chosen slice is pressed and also named in the heading, "3 sessions in the last 24 h" (ux/rounds/R-03/shots/slice-kpi-averages-1440x900-dark-02.jpg). A search says "1 session matching in the last 72 h" (ux/rounds/R-03/shots/find-session-by-search-1440x900-light-02.jpg). A chosen lane changes the hint to "Click the agent again to show all" and marks the agent row (ux/rounds/R-03/shots/agent-lane-1440x900-light-03.jpg). |
| 3 | Nothing required hidden | partial | The details of a timeline mark show only on mouse hover, and no mark takes focus (UXF-014; ui/app/src/components/Timeline.vue, onMove and the tooltip; the only tabindex is on the lane-hit rect). The tile trend marks show a line with no values, period or scale (UXF-015, target/ux/measure/shots/slice-kpi-averages-1280x720-light-01.jpg). At 390x844 the lane keeps its whole name and cost (target/ux/measure/shots/agent-lane-390x844-light-04.jpg, "Sub-agent 1 $0.07"). |
| 4 | Stable layout | partial | At 390x844 a search wraps the heading line, and the search box moves down 19 px while the user types in it (UXF-016; target/ux/measure/find-session-by-search-390x844-light.json, layout_shift.score 0.028; frames -00 and -01). At 24 h the trend marks wrap two tile labels, and their values drop 18 px when the slice changes (UXF-015; target/ux/measure/shots/slice-kpi-averages-1280x720-light-01.jpg). layout_shift.score on all other runs is at most 0.0087, and 0 on every embed-session run (target/ux/measure/embed-session-1440x900-light.json). |
| 5 | Provenance of every value | partial | With a search, the heading and the figures now count only the matching session, "1 session matching … $0.38", Sessions 1 (ux/rounds/R-03/shots/find-session-by-search-1440x900-light-02.jpg). The trend marks name no period and no scale: Sessions draws the same shape for 3 sessions and for 1 (UXF-015, target/ux/measure/shots/find-session-by-search-1024x768-light-00.jpg against -01.jpg). Other values say where they come from: "at API list price", "tokens, any agent", "of input tokens read from cache" (ux/rounds/R-03/shots/agent-lane-1440x900-light-03.jpg). |
| 6 | Errors cheap | partial | The ✕ in the box clears a wrong search (ux/rounds/R-03/shots/find-session-by-search-1440x900-light-02.jpg), and one click releases a wrong lane (ux/rounds/R-03/shots/agent-lane-1440x900-light-03.jpg). A wrong session costs the whole search again: in the committed source (HEAD e67e964), "← Sessions" calls go({ page: 'overview' }) with neither the search nor the slice (UXF-010; ui/app/src/pages/SessionPage.vue, the crumbs link). |
| 7 | Words the user can say | partial | The counts now take the right plural: "1 session matching", "1 secret exposure" (ux/rounds/R-03/shots/find-session-by-search-1440x900-light-02.jpg, ux/rounds/R-03/shots/agent-lane-1440x900-light-03.jpg). A check's status is still a bare count, "Unknown · 1 (1 possible)", "Found · 1" (UXF-012, ux/rounds/R-03/shots/failing-check-1440x900-light-02.jpg). |
| 8 | The counterpart's time respected | not observed | See § 4. |
| 9 | Keyboard and pointer parity | partial | No run uses the keyboard. By the code, the lane answers Space as well as Enter (ui/app/src/components/Timeline.vue, @keydown.space.prevent on the lane-hit rect). The details of a mark still need a mouse hover (UXF-014). |
| 10 | Recognition over recall | partial | The legend names every mark of the timeline (ux/rounds/R-03/shots/agent-lane-1440x900-light-03.jpg). Going back to the list makes the user remember the search and type it again (UXF-010, by the code cited under 6). |
| 11 | Calm by default | pass | Nothing moves between moments. Colour marks only a cause: the red "1 refused" in the list, the orange "!" of a found check, a static "Live" (ux/rounds/R-03/shots/slice-kpi-averages-1440x900-dark-02.jpg, ux/rounds/R-03/shots/failing-check-1440x900-light-02.jpg). |
| 12 | One state vocabulary | partial | The overview and the session page now use the same names for a figure: "Cache hit share", "Waiting on a human", "at API list price" (ux/rounds/R-03/shots/find-session-by-search-1440x900-light-02.jpg against ux/rounds/R-03/shots/failing-check-1440x900-light-02.jpg). A failed check is still "Found" in its row, "1 found" in the card head and "the check it failed" on the scenario card (UXF-012, ux/rounds/R-03/shots/failing-check-1440x900-light-02.jpg). |
| 13 | A wrong cue recovered in one action | pass | One click on a chosen lane releases it, as its hint says, "Click the agent again to show all" (ux/rounds/R-03/shots/agent-lane-1440x900-light-03.jpg). The ✕ in the box clears a search (ux/rounds/R-03/shots/find-session-by-search-1440x900-light-02.jpg). |
| 14 | Unmistakable end state | pass | All 50 runs end with the target in view and right (completion.right true in every target/ux/measure/*.json). The search ends on one row, under a heading and figures that count that row (ux/rounds/R-03/shots/find-session-by-search-1440x900-light-02.jpg). agent-lane at 390x844 now ends right (target/ux/measure/agent-lane-390x844-dark.json). |
| 15 | Readable in every theme; key data at 14 px | partial | No moment of any run reports a problem, in either theme (every target/ux/measure/*.json). Both completion frames read clearly (contact-light.jpg, contact-dark.jpg). The lane label, which the agent-lane task reads, is drawn at 12.5 px (name) and 12 px (model and cost) (ui/app/src/components/Timeline.vue .lane-name, .lane-meta; ux/rounds/R-03/shots/agent-lane-1440x900-light-03.jpg, "model-demo-large · $0.07"). The same cost shows at 14 px in the Agents row, which the choice highlights. |
| 16 | Focus follows the work | partial | Choosing a lane filters the event log, which is below the fold at 1440x900 (ux/rounds/R-03/shots/agent-lane-1440x900-light-03.jpg). After opening the session, the failed check is below the fold at 1280x720, 1024x768 and 390x844 (UXF-013; target/ux/measure/failing-check-1024x768-light.json "look the target: 3", "scroll 139.890625"; failing-check-390x844-light.json "scroll 449.859375"). |

## 2. Findings filed

Cost is left out of every record: this project does not size work.

| id | title | severity | class | sessions | cost |
|---|---|---|---|---|---|
| UXF-015 | The tile trend marks carry no period or scale, and at 24 h they push two tile labels onto two lines | S3 | noise | unlabelled mark in 4 of 5 scenarios (every overview frame over 720 px wide); wrapped labels in slice-kpi-averages at 1920x1080, 1440x900, 1280x720, 6 of 50 runs | not estimated |
| UXF-016 | On a narrow screen the search box moves down while the user types in it | S3 | layout | find-session-by-search at 390x844: 1 of 5 scenarios, 2 of 50 runs | not estimated |

Open records, all still showing in R-03; records unchanged:

- UXF-010: no run goes back. In the committed source (HEAD e67e964) the "← Sessions" link goes to the overview without the search or
  the slice (ui/app/src/pages/SessionPage.vue, the crumbs link).
- UXF-012: "Unknown · 1 (1 possible)" and "Found · 1" beside "1 found" in every failing-check,
  agent-lane and embed-session frame that shows the Checks card
  (ux/rounds/R-03/shots/failing-check-1440x900-light-02.jpg).
- UXF-013: failing-check at 1280x720 still finds the check at glance 2 and scrolls once
  (target/ux/measure/failing-check-1280x720-light.json; target/ux/measure/shots/failing-check-1280x720-light-02.jpg).
- UXF-014: no run hovers. Marks still show their details only on mousemove, and none takes focus
  (ui/app/src/components/Timeline.vue).

Not filed:

- Heuristic 1: its partial costs no time beyond UXF-013.
- Heuristic 15: the 12 px lane cost is not filed, because the task's truth also stands at 14 px in
  the highlighted Agents row. The closed UXF-007 states its fix as "at 14 px", but its regression
  asset (ui/app/e2e/findings.spec.ts#UXF-007) checks only 12 px or more.
- Heuristic 16: the event log below the fold is not filed, because no scenario reads the log.
- The closed UXF-006, UXF-007 (390x844 end state), UXF-008 (Space) and UXF-009 (plurals and figure
  names) no longer show in the frames or the code cited above.

## 3. Decision

No decision this round: the round dir holds no A and no B.

Decision: no view, no design decision is open in R-03.

## 4. Not observed

- 8 The counterpart's time respected. The dashboard has no live counterpart, and the round measures
  no load time. To show it next round: measure the time from opening to the target fully drawn on
  the session and embed pages (a host page waits on the embed), or add a scenario in which a second
  person waits on the reader.
