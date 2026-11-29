# R-07 heuristic review (L7)

Verdict: 6 pass, 8 partial, 1 fail (1 not observed).

Judged from the frames first: the contact sheets (`shots/contact-light.jpg`, `shots/contact-dark.jpg`,
`shots/contact-light-completion.jpg`, `shots/contact-dark-completion.jpg`) and every per-run frame
in `shots/`; then the moments and bot logs in `raw/` (90 runs, 9 cards, five viewports, both
themes), the scenario cards and the adapter. No live probe this round: no extra shots, no build.
Where a frame cannot show a behaviour, the app source of the measured build (commit de16166) is
cited beside it. There are no recordings of people: "run file, moment" stands in for
"recording @ second". 80 of 90 runs end right; the 10 quiet-session runs end "not right: the
target reads "✓ Waiting on human Passed Looks for: …", without "Turn end"" (`raw/quiet-session-*.json`,
`completion.error`). No moment lists a problem.

## 1. Heuristics

| # | heuristic | verdict | evidence |
|---|---|---|---|
| 1 | One next thing | pass | The session page names its one action, "Click an agent to focus it", and after the choice "Click the agent again to show all" (`shots/quiet-session-1440x900-light-02.jpg`, `shots/agent-lane-1440x900-light-03.jpg`). "1 refused" under Tool calls is a link (`shots/failing-check-1440x900-dark-02.jpg`). Every card's bot log has at most 3 looks before an act (`raw/*.json`, `screen_only.time_to_act_steps.max` ≤ 3). |
| 2 | State in words | partial | Checks say their verdict beside the icon ("Found · 1 match", "Not certain · 1 possible match", "Passed"), and a passed check now reads "Looks for: …" (`shots/failing-check-1440x900-dark-02.jpg`, `shots/quiet-session-1440x900-light-02.jpg`). Two states are not said: on Read the logs no word says the session ended, the lane shows only the prompt's mark (same frame; UXF-034, open); in the Tool calls view of Sub-agent 1 the one row, "Shell · Bash · 48 B", does not say the call was refused (`shots/sub-agent-tools-1440x900-light-06.jpg`; UXF-035, new). |
| 3 | Nothing required hidden | partial | The card's "Turn end" is behind All: Key events open on the prompt and the start, so all 10 quiet-session runs end not right (`raw/quiet-session-1440x900-light.json`, moment "completion"; UXF-034). At 1024x768 and 390x844 the Agents table drops its Tool calls column and with it "1 refused" (`shots/contact-light-completion.jpg`, tiles agent-lane, refused-call and sub-agent-tools at 1024x768); the tile keeps it. The failed check is in view at 1280x720 after one scroll and the run ends right (`raw/failing-check-1280x720-light.json`, moment "completion"). |
| 4 | Stable layout | partial | No motion between frames; `layout_shift.score` at most 0.0121 (search on the list at 390x844, `raw/find-session-by-search-390x844-light.json`). The event log's columns still follow the rows: at 1440x900 the Agent heading stands at x 395 and What at 758 on Decisions (`shots/refused-call-1440x900-light-05.jpg`), at x 472 and 915 on Tool calls of Sub-agent 1 (`shots/sub-agent-tools-1440x900-light-06.jpg`). UXF-029, open, seen again. |
| 5 | Provenance of every value | partial | The total says "at API list price"; tile notes say what was counted (`shots/quiet-session-1440x900-light-02.jpg`). On Read the logs one span has two values: "10 s wall" in the header and "10 s · 100% of wall time" in the tile, "Wall time 9 s" in the Agents table, whose heading's title says "From the agent's first event to its last" while the column counts from the first turn (same frame; `ui/app/src/session.ts` line 162 and `ui/app/src/components/AgentTable.vue` lines 22 and 46 at de16166). The list says "10 s" (`shots/slice-kpi-averages-1440x900-dark-02.jpg`). Not filed: no run shows a misreading or an extra action. |
| 6 | Errors cheap | pass | "← Sessions" returns with search and slice kept (`shots/back-to-list-1440x900-light-04.jpg`; `raw/back-to-list-1440x900-light.json`, moment "completion", right in 10 of 10 runs). A wrong agent is undone by "Sub-agent 1 only ✕" or one more click on the lane, a wrong filter by one chip (`shots/sub-agent-tools-1440x900-light-06.jpg`). |
| 7 | Words the user can say | partial | Labels read out unchanged ("Key events", "Tool calls", "Sub-agent 1 only", "Waiting on human"). Raw values remain in the log: "Accept · PermissionMode" (`shots/refused-call-1440x900-light-05.jpg`, last row). The tool's category and name stand side by side, "Shell" and "Bash" (`shots/sub-agent-tools-1440x900-light-06.jpg`). Not filed: no run is slowed. |
| 8 | The counterpart's time respected | not observed | No card has a counterpart or a wait; the fixtures answer at once. |
| 9 | Keyboard and pointer parity | partial | Every bot action is a click; no run of this round goes by keyboard. The chosen lane carries a visible focus ring (`shots/agent-lane-1440x900-light-03.jpg`). The event filters are still `role="radio"` buttons with only a click handler and the default Tab stop (`ui/app/src/components/EventLog.vue` lines 176-185 at de16166). UXF-028, open, seen again. |
| 10 | Recognition over recall | pass | The legend stands over the timeline; the chosen lane is boxed, its Agents row washed, the chosen chip outlined, and the agent filter named in the chip row (`shots/sub-agent-tools-1440x900-dark-06.jpg`); slice and search are kept on the way back (`shots/back-to-list-1440x900-light-04.jpg`). |
| 11 | Calm by default | pass | No animation across any frame sequence; red only on the refusal and its marks (`shots/refused-call-1440x900-light-05.jpg`); the quiet session carries no alert colour (`shots/quiet-session-1440x900-light-02.jpg`). |
| 12 | One state vocabulary | partial | Checks use one set on every card. The refusal is "1 refused" in the list, the tile and the Agents table, "Refused" in the legend, "Refuse · Classifier" in red in Decisions (`shots/slice-kpi-averages-1440x900-dark-02.jpg`, `shots/refused-call-1440x900-light-05.jpg`), and nothing on the same call in Tool calls (`shots/sub-agent-tools-1440x900-light-06.jpg`; UXF-035). On the chosen Agents row "1 refused" turns plain ink (same frame), by design for contrast on the wash (`ui/app/src/components/AgentTable.vue` lines 78-81 at de16166). |
| 13 | A wrong cue recovered in one action | pass | No guidance cue (adapter `guidance_cue: null`); every wrong choice above is undone in one click, and the hint says how for the lane ("Click the agent again to show all", `shots/agent-lane-1440x900-light-03.jpg`). |
| 14 | Unmistakable end state | fail | On the fixed card quiet-session the end state does not read: 10 of 10 runs end not right, "without "Turn end"" (`raw/quiet-session-*.json`, moment "completion"); the lane draws only its axis and the prompt's mark, Checks says "nothing found", the top bar says "Live" (`shots/quiet-session-1440x900-light-02.jpg`, `shots/quiet-session-1440x900-dark-02.jpg`). UXF-034, open. The other eight cards end right in every run, with the chosen slice, lane and filter shown as chosen. |
| 15 | Readable in every theme; key data at 14 px or more | partial | Both themes read at every viewport (`shots/contact-dark-completion.jpg`, `shots/sub-agent-tools-1440x900-dark-06.jpg`); the embed's last time labels no longer touch (`shots/embed-session-1440x900-dark-01.jpg`). The answers of three cards (lane cost "$0.07", "Found · 1 match", "1 refused") stay in the 12 to 12.5 px text, as the owner decided (UXF-030, closed as decided A; not filed again). |
| 16 | Focus follows the work | pass | Choosing Sub-agent 1 on the lane marks the lane, washes its Agents row and narrows the log with its counts (All 25 to All 7) and the chip "Sub-agent 1 only ✕" (`shots/sub-agent-tools-1440x900-light-06.jpg`; `raw/sub-agent-tools-1440x900-light.json`, moments "after the lane of Sub-agent 1" to "completion"). The way to the log is two scrolls (264 and 91 px at 1440x900, same run's log). |

Open findings seen again this round, with the evidence above: UXF-028 (9), UXF-029 (4), UXF-034
(2, 3, 14). None is filed again.

## 2. Findings filed

| id | title | severity | class | sessions | cost |
|---|---|---|---|---|---|
| UXF-035 | In the Tool calls view the refused Bash call of Sub-agent 1 reads like a call that ran, with no word or colour for the refusal | S3 | copy | sub-agent-tools, 10 of 10 runs (the truth row), every viewport, both themes | S |

`found_on`: A (the only version this round).

## 3. Decision

No decision this round.

## 4. Not observed

- 8 (the counterpart's time respected): no card has a counterpart or a wait. Next round: a card on
  a session still running, or a log over one page ("Show 60 more"), with the stub delaying its
  answer.
- 9 is judged from the source only: no run goes by keyboard. Next round: a keyboard path on
  sub-agent-tools (Tab to the lane, Enter, the filters by arrow keys) recorded like the click path.
