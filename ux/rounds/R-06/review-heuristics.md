# R-06 heuristic review (L7)

Verdict: 4 pass, 11 partial, 0 fail (1 not observed).

Judged from the shots and the pages alone: the frames in `shots/` and every frame of the measure
run (`target/ux/measure/R-06/shots/`, both themes, five viewports), the moments and bot logs in
`raw/` (metric numbers not used), the scenario cards, the adapter, the findings records, the app
source in `ui/app/src`, and scratch Playwright probes on the fixtures against the measured build
(`target/ux-r06/www-before`, no network). There are no recordings of people: "run file, moment"
stands in for "recording @ second". Frames cited from the measure run were copied to
`shots/review-*`. A is the page as built; B is `?layout=b` (decision R-03-D1, runs named `+B`).
All 100 runs end right and list no problem (`raw/*.json`, `completion.right`, `moments[].problems`).

## 1. Heuristics

| # | heuristic | verdict | evidence |
|---|---|---|---|
| 1 | One next thing | partial | No guidance cue by design (adapter `guidance_cue: null`). "1 refused" under Tool calls is now a link (`shots/failing-check-1440x900-light-02.jpg`). The session page names one action, "Click an agent to focus it", also on Read the logs, which has one agent, where focusing it changes nothing (`shots/quiet-session-1440x900-light-02.jpg`). The found check names no next step (`shots/failing-check-1440x900-light-02.jpg`). On B the hint is in view at 1280x720 while the lanes it names are not (`shots/decision-b-agent-lane-1280x720.jpg`; UXF-021, open). |
| 2 | State in words | partial | Every check says its verdict beside its icon ("Found · 1 match", "Not certain · 1 possible match", "Passed"), and the refused decision reads "Refuse · Classifier" (`shots/review-refused-call-1280x720-light-05.jpg`). But a passed check prints its condition as a statement of what happened: "Waiting on human · Passed" over "the main agent waited more than 30 minutes for the human", below a tile "Waiting on a human 0% · 0 s" (`shots/quiet-session-1440x900-light-02.jpg`, `shots/review-quiet-checks-1440x900-light.png`; `raw/quiet-session-1440x900-light.json`, moment "completion"). UXF-033. No word on the quiet session's page says it ended (UXF-034). |
| 3 | Nothing required hidden | partial | On A the failed check is cut at the bottom edge at 1280x720 (`shots/decision-a-failing-check-1280x720.jpg`; `raw/failing-check-1280x720-light.json`, log "look the target: 2", "scroll 51.65625"); UXF-013, open. On B the lanes are below the fold at 1280x720, 1024x768 and 390x844 (`shots/decision-b-agent-lane-1280x720.jpg`; `raw/agent-lane+B-1280x720-light.json`, "look the lane of Sub-agent 1: 3", "scroll 153.5"); UXF-021, open. On Read the logs the model turn and the turn end are behind "All 4"; Key events show the prompt and the start only (`shots/review-quiet-events-1440x900-light.png`); UXF-034. At 390x844 the refused row now names its agent and both runs end right (`raw/refused-call-390x844-light.json` and `-dark.json`, moment "completion"). |
| 4 | Stable layout | partial | No motion in any frame; the session page while its views wait shows one card, "Reading the session…" (`shots/review-loading-session-1440x900-light.png`, probe with a 3 s delay), then the page. The event log's columns still move at each filter press: probe at 1280x720, the Agent heading at x 282, 254, 328, 302, 350 for Key events, All, Prompts, Decisions, Tool calls, the Size heading between 915 and 1042; the same numbers as R-05. UXF-029, open, seen again. |
| 5 | Provenance of every value | partial | The total says "at API list price", tile notes say what was counted (`shots/quiet-session-1440x900-light-02.jpg`). On Read the logs one duration has two values: "10 s wall" in the header and "10 s · 100% of wall time" in the tile, "Wall time 9 s" in the Agents table, with nothing that says which span each measures (same frame). Not filed: no run shows a misreading or a cost in actions. |
| 6 | Errors cheap | pass | "← Sessions" returns with search and slice kept, one action (`shots/back-to-list-1440x900-dark-04.jpg`; `raw/back-to-list-1440x900-light.json`, moment "completion", right in 10 of 10 runs); a slice, a filter or a lane is changed by one click (`raw/slice-kpi-averages-*.json`, `raw/refused-call-*.json` logs, one act each). |
| 7 | Words the user can say | partial | Labels read out unchanged on both pages, but raw values remain: "Accept · PermissionMode" in the event log (`shots/review-refused-call-1280x720-light-05.jpg`), "Turn end · End turn" (`shots/review-quiet-events-1440x900-light.png`, probe after "All"). The header of Read the logs reads "Nov 20, 11:00 – 11:00 · 10 s wall" (`shots/quiet-session-1440x900-light-02.jpg`): UXF-024, open, seen again on the new card. |
| 8 | The counterpart's time respected | not observed | No card has a counterpart; the fixtures answer at once. A probe that delays the views 3 s shows the page saying "Reading the session…" (`shots/review-loading-session-1440x900-light.png`); no one else waits on it. |
| 9 | Keyboard and pointer parity | partial | Every card has a keyboard path; probe: from the list 8 Tab stops reach the row of Read the logs, Enter opens it and focus lands on its title. The event filters ignore the arrow keys: probe at 1280x720, ArrowRight twice on "Key events" leaves focus and choice there, and all ten chips have tabIndex 0. UXF-028, open, seen again. |
| 10 | Recognition over recall | pass | The legend stands over the timeline; the slice and the search stay in view and are kept on the way back (`shots/back-to-list-1440x900-dark-04.jpg`); the chosen lane is boxed and marked in the Agents table (`shots/agent-lane-1440x900-dark-03.jpg`); the chosen filter is outlined (`shots/review-refused-call-1280x720-light-05.jpg`). |
| 11 | Calm by default | pass | No animation in any frame sequence; red only on the refused call and its marks (`shots/refused-call-1440x900-dark-05.jpg`); the quiet session has no alert colour at all (`shots/quiet-session-1440x900-dark-02.jpg`). |
| 12 | One state vocabulary | partial | Checks use one set across the cards. The refusal is "1 refused" in the list and the tile, "Refused" in the legend, "Refuse" in the log, and the Agents table gives Sub-agent 1 "1" tool call with no refusal (`shots/agent-lane-1440x900-dark-03.jpg`): UXF-032, open, seen again. While the views load, the top bar says "Connecting" beside the same green dot that otherwise means "Live" (`shots/review-loading-session-1440x900-light.png`). Not filed. |
| 13 | A wrong cue recovered in one action | pass | No guidance cue; a wrong filter, slice or lane is undone in one click, a wrong session in one ("← Sessions", search and slice kept: `raw/back-to-list-1280x720-light.json`, moment "completion", right). |
| 14 | Unmistakable end state | partial | The chosen slice is pressed, the chosen lane boxed with "Click the agent again to show all", the chosen filter outlined (`shots/agent-lane-1440x900-dark-03.jpg`, `shots/slice-kpi-averages-1440x900-light-02.jpg`). On quiet-session the end state is the word "Passed" under a sentence that says the opposite (UXF-033), and the session itself reads as unfinished: an empty lane and a log that ends at the human's prompt (`shots/review-quiet-timeline-1440x900-light.png`, `shots/review-quiet-events-1440x900-light.png`). UXF-034. |
| 15 | Readable in every theme; key data at 14 px or more | partial | Both themes read well (`shots/quiet-session-1440x900-dark-02.jpg`, `shots/refused-call-1440x900-dark-05.jpg`). On the embed the last two time labels still print over each other at 1440x900 ("09:20:1509:20:20", `shots/embed-session-1440x900-light-01.jpg`): UXF-027, open, seen again. The truths stay in the smallest text: probe, the quiet card's "Passed" and its line at 12.5 px; the lane cost "$0.07" in `shots/agent-lane-1440x900-dark-03.jpg`: UXF-030, open, seen again, now on a fourth card. |
| 16 | Focus follows the work | partial | Opening a session moves focus to its title (probe: `h1 tabindex=-1`, "Fix the planner"). Back on the list focus is on the body, after "← Sessions" and after the browser's Back alike (probe at 1440x900, url `?slice=24h&q=planner`): UXF-022, open, seen again. |

Open findings seen again this round, with the evidence above: UXF-013 (3), UXF-021 (1, 3),
UXF-022 (16), UXF-024 (7), UXF-027 (15), UXF-028 (9), UXF-029 (4), UXF-030 (15), UXF-032 (12).
None is filed again.

## 2. Findings filed

| id | title | severity | class | sessions | cost |
|---|---|---|---|---|---|
| UXF-033 | A passed check prints what it looks for as if it had happened, so "Passed" stands beside "the main agent waited more than 30 minutes for the human" | S2 | copy | quiet-session 10 of 10 runs (the truth row); the Port the store check list in failing-check, agent-lane, refused-call, embed-session, every run | S |
| UXF-034 | A session with one model turn and no tool calls shows the agent's work nowhere on its lane, and its Key events end at the human's prompt | S3 | layout | quiet-session, 10 of 10 runs | S |

`found_on`: UXF-033 both (B moves the Checks card and keeps its text,
`shots/decision-b-agent-lane-1280x720.jpg`); UXF-034 A (the quiet session has no found check,
so B draws the same page).

## 3. Decision

R-03-D1: B puts the Agents and Checks row above the timeline when a check is found
(`?layout=b`), measured on failing-check and agent-lane.

No heuristic's verdict differs between A and B. Both are partial on 1 and 3 at the gating
viewports, for opposite reasons, as in R-05:

- 3 on A: the failed check is cut at the bottom edge at 1280x720 and below the fold at 1024x768
  (`shots/decision-a-failing-check-1280x720.jpg`; `raw/failing-check-1280x720-light.json`
  scroll 52 px, `-1024x768-` 40 px). 3 on B: the lanes are below the fold at 1280x720,
  1024x768 and 390x844 (`shots/decision-b-agent-lane-1280x720.jpg`;
  `raw/agent-lane+B-1280x720-light.json` scroll 154 px, `-1024x768-` 160 px, `-390x844-` 549 px).
- 1 on A and on B: neither names a next step for the found check; on B the hint "Click an agent
  to focus it" stands in view at 1280x720 while the lanes it names do not
  (`shots/decision-b-agent-lane-1280x720.jpg`, `shots/decision-a-failing-check-1280x720.jpg`).

Screen-only actions (acts and scrolls in `raw/` logs), one theme, the same in both: A 18
(failing-check 8, agent-lane 10), B 19 (6, 13); at the two gating viewports A 7 (3, 4), B 7
(2, 5). B saves the anchor card failing-check one scroll at 1280x720 and 1024x768 and costs
agent-lane one at 1280x720, 1024x768 and 390x844. UXF-033 is on both versions.

R-05-D1 (UXF-030, 14 px for three answers): no B is built, so it cannot be judged this round.

Decision: no view, A and B are partial on the same heuristics (1 and 3) and trade a scroll on failing-check for a scroll on agent-lane, 7 screen-only actions each at the gating viewports and 18 against 19 over all five.

## 4. Not observed

- 8 (the counterpart's time respected): no card has a counterpart or a wait. Next round: a card on
  a session that is still running or a log over one page ("Show 60 more"), with the stub
  delaying its answer, to judge what the page shows and asks of the person while it waits.
