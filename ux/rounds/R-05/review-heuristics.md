# R-05 heuristic review (L7)

Verdict: 6 pass, 8 partial, 1 fail (1 not observed).

Judged from the frames (`shots/`, every frame of the round's measure run), the run files in
`raw/` (moments, problems, log, completion, metrics), the scenario cards, the adapter, the
findings records, the app source in `ui/app/src`, and a scratch Playwright probe on the
fixtures (built app, no network). No people and no recordings: "run file @ moment" stands in
for "recording @ second". Frames cited from the measure run were copied to `shots/review-*`.
A is the page as built; B is `?layout=b` (decision R-03-D1, runs named `+B`).

## 1. Heuristics

| # | heuristic | verdict | evidence |
|---|---|---|---|
| 1 | One next thing | partial | No guidance cue by design (adapter `guidance_cue: null`). The overview names its controls (search, slice) and the session page names one action, "Click an agent to focus it" / "Click the agent again to show all" (`shots/review-agent-lane-1280x720-light-03.jpg`). The session's one problem figure, "1 refused" in the Tool calls tile, leads nowhere: plain text, the event log at y 1065 (`shots/review-refused-call-1280x720-light-01.jpg`; `raw/refused-call-1280x720-light.json` @ "scroll toward the Decisions filter", look 3, scroll 444 px). UXF-026. |
| 2 | State in words | pass | Every check says its state beside its icon: "Found · 1 match", "Not certain · 1 possible match", "Passed" (`shots/failing-check-1440x900-light-02.jpg`). The refused decision reads "Refuse · Classifier", red and in words (`shots/review-refused-call-1280x720-light-03-full.jpg`). The heading says the slice and the search in words: "1 session matching in the last 72 h" (`shots/review-find-session-by-search-1280x720-light-02.jpg`). |
| 3 | Nothing required hidden | fail | At 390x844 the event log drops its Agent column; the refused row does not say which agent asked and the run ends wrong in both themes (`raw/refused-call-390x844-light.json` @ "completion", `completion.right` false; `shots/review-phone-refused-row-390x844.png`). UXF-025. At the gating viewports, partial: on A the failed check is cut at the bottom edge at 1280x720 (UXF-013, `shots/decision-a-failing-check-1280x720.jpg`), on B the lanes are below the fold (UXF-021, `shots/decision-b-agent-lane-1280x720.jpg`). At 1024x768 a lone sixth tile pushes the page down 118 px (`shots/review-failing-check-1024x768-light-01.jpg`). UXF-031. |
| 4 | Stable layout | partial | No motion and `layout_shift.score` at most 0.0121 in all 90 runs (`raw/*.json` metrics). But the event log's columns move at each filter press: Agent at x 282, 254, 328, 302, 350 for Key events, All, Prompts, Decisions, Tool calls at 1280x720 (`shots/review-columns-key-events-1280x720.png` against `shots/review-columns-tool-calls-1280x720.png`). The session list shifts its columns on a search, less (`shots/find-session-by-search-1280x720-light-02.jpg` against the start frame). UXF-029. |
| 5 | Provenance of every value | partial | The total says "at API list price", tile notes say what was counted ("tokens, any agent", "of input tokens read from cache"), the trend marks carry a period in their tooltip (`shots/review-slice-kpi-averages-1280x720-dark-01.jpg`). With an agent focused the event log narrows to it ("Sub-agent 1 only ✕", All 7), while the tiles ("Tool calls 3 · 1 refused") and the Running cost ("$0.55") stay those of the whole session and do not say so (`shots/review-agent-lane+B-1280x720-light-04.jpg`; probe). Not filed: no run shows a misreading or a cost in actions. |
| 6 | Errors cheap | pass | A search is cleared by the ✕ in the box (1 action, `shots/review-find-session-by-search-1280x720-light-02.jpg`); a slice, a filter or a lane is changed by one click; a focused lane is undone by clicking it again or by "Sub-agent 1 only ✕" (`shots/review-agent-lane-1280x720-light-03.jpg`); "← Sessions" keeps search and slice (`raw/back-to-list-*.json`, completion right in 10 of 10). |
| 7 | Words the user can say | partial | Labels read out unchanged on both pages, but the event log prints raw values: "Accept · PermissionMode" (`shots/review-phone-refused-row-390x844.png`), "Ttl expired" (`shots/review-columns-key-events-1280x720.png`). Not filed: the card's truth ("Refuse", "Classifier") reads fine; the cost is one translation per row. |
| 8 | The counterpart's time respected | not observed | No counterpart in any card; every view answers from fixtures at once. |
| 9 | Keyboard and pointer parity | partial | Every card has a keyboard path (gate 5), lanes take Enter, Space and the arrow keys (`Timeline.vue` lines 357-377). The event filters are a radio group that ignores the arrow keys and makes each of ten chips a Tab stop (probe: ArrowRight on "Key events" leaves focus and choice there, `shots/review-filters-arrowright-1280x720.png`). UXF-028. |
| 10 | Recognition over recall | pass | The legend stands over the timeline, the slice and search stay in view on the overview and are kept on the way back (`shots/back-to-list-1440x900-light-04.jpg`), the chosen filter and lane stay marked (`shots/review-refused-call-1280x720-light-03-full.jpg`). |
| 11 | Calm by default | pass | No animation or transition in `ui/app/src`; the Live mark is a still dot; layout shift at most 0.0121 per run; red only on the refused call and its marks (`shots/review-refused-call-1440x900-dark-05.jpg`). |
| 12 | One state vocabulary | partial | Checks use one set (Found, Not certain, Passed; "1 found" in the card head). The refusal is "Refused" in the legend, "1 refused" in the tile, "Refused then retried" in the checks, but "Refuse" in the event log (`shots/review-refused-call-1280x720-light-03-full.jpg`). Not filed: no time cost seen. |
| 13 | A wrong cue recovered in one action | pass | No guidance cue; a wrong filter, slice or lane is undone in one click, a wrong session in one ("← Sessions", search and slice kept: `raw/back-to-list-1280x720-light.json` @ "completion", right). |
| 14 | Unmistakable end state | pass | The chosen slice is pressed, the chosen lane boxed with "Click the agent again to show all", the chosen filter outlined (`shots/review-agent-lane-1280x720-light-03.jpg`, `shots/review-refused-call-1280x720-light-03-full.jpg`); 88 of 90 runs end right, the 2 wrong ones are UXF-025 (a missing value, not an unclear end). |
| 15 | Readable in every theme; key data at 14 px or more | partial | Both themes read well (`shots/review-refused-call-1440x900-dark-05.jpg`, `shots/review-slice-kpi-averages-1280x720-dark-01.jpg`). On the embed the last two time labels print over each other at 1280x720 and 1440x900 (`shots/review-embed-ticks-1440x900.png`), UXF-027. The truths of three cards are 12 to 12.5 px (lane cost, check status, "1 refused"), UXF-030. The run files' "svg text runs past its svg vertically" problems (Running cost title and total, 2-3 px above the svg) show as nothing in any frame: the svg does not clip. |
| 16 | Focus follows the work | partial | Opening a session moves focus to its title; choosing a lane marks the same agent in the Agents table (`shots/review-agent-lane+B-1280x720-light-04.jpg`). Back on the list focus starts at the top (UXF-022, open). |

## 2. Findings filed

| id | title | severity | class | sessions | cost |
|---|---|---|---|---|---|
| UXF-025 | On a phone the event log drops its Agent column, so the refused decision does not say which agent asked | S2 | layout | refused-call 390x844, 2 of 10 runs end wrong | M |
| UXF-026 | The tile note "1 refused" leads nowhere; the refused call is in the event log, four cards further down | S3 | affordance | refused-call, 10 of 10 runs (4 actions, 2 scrolls) | S |
| UXF-027 | On the embed page the timeline's last two time labels print over each other at 1280x720 and 1440x900 | S3 | layout | embed-session, 4 of 10 runs (widths 1260-1520) | S |
| UXF-028 | The event filters are radios that ignore the arrow keys, and each of the ten is its own Tab stop | S3 | input | refused-call by keyboard | S |
| UXF-029 | The event log's columns move sideways at each filter press | S3 | layout | refused-call, every run | S |
| UXF-030 | The answers of three cards print at 12 to 12.5 px, under the 14 px of key data | S3 | layout | agent-lane, failing-check, refused-call, every run | S |
| UXF-031 | At 1024x768 the sixth figure tile of the session page wraps alone onto a second row and pushes everything below it down 118 px | S3 | layout | failing-check (A), agent-lane (B), embed-session at 1024x768, 6 runs | S |

`found_on`: UXF-027 A (the embed has no B); the rest both (B changes neither the event log, the
tiles nor their grid).

## 3. Decision

R-03-D1: B puts the Agents and Checks row above the timeline (`?layout=b`), measured on
failing-check and agent-lane.

No heuristic's verdict differs between A and B. Both are partial on 1 and 3 at the gating
viewports, for opposite reasons:

- 3 on A: the failed check is cut at the bottom edge at 1280x720 and below the fold at 1024x768
  (`shots/decision-a-failing-check-1280x720.jpg`, `shots/review-failing-check-1024x768-light-01.jpg`;
  `raw/failing-check-1280x720-light.json` scroll 52 px, `-1024x768-` 140 px). 3 on B: the lanes
  are below the fold at 1280x720, 1024x768 and 390x844 (`shots/decision-b-agent-lane-1280x720.jpg`;
  `raw/agent-lane+B-1280x720-light.json` scroll 154 px, `-1024x768-` 260 px, `-390x844-` 608 px).
- 1 on A and on B: the page names no next step for the found check or the refusal; B shows the
  found check first, A the lanes the hint "Click an agent to focus it" points at. On B that hint
  stands in view at 1280x720 while the lanes it names do not.

Screen-only actions over both cards, all five viewports, one theme: A 19 (failing-check 8,
agent-lane 11), B 19 (6, 13); at the two gating viewports A 7, B 7. On B the chosen agent can be
picked from the Agents row in view, and it is marked there (`shots/review-agent-lane+B-1280x720-light-04.jpg`),
but the lane the card asks to read stays below the fold. UXF-031 (the lone tile at 1024x768)
costs both versions their scroll at that width.

Decision: no view, A and B are partial on the same heuristics (1 and 3) and trade one scroll for one scroll, 19 screen-only actions each over failing-check and agent-lane at all viewports and 7 each at the gating ones.

## 4. Not observed

- 8 (the counterpart's time respected): no card has a counterpart or a wait. Next round: a card
  on a slow or live answer (a session that is still running, a page of more than 500 events with
  "Show 60 more"), with the stub delaying its answer, to see what the page shows while it waits.
