# S-05 heuristic review (L7)

5 pass, 9 partial, 1 fail (1 not observed)

Inputs: the completion frames of both contact sheets (9 scenarios x 5 viewports x 2 themes), the 26
per-run frames in `shots/`, the scenario cards (rotating card: deployment-ends-from-ladder), the
page sources under `docs/` and `website/src/` at HEAD 374222d, and the built site in
`website/build/`, served locally and probed with Playwright at 1440x900, 1280x800, 1024x768 and
390x844. The round has no recordings of people; nothing below was seen live. Shots this review
took: `shots/review-ladder-link-1440x900-light.png`,
`shots/review-deployment-life-1440x900-light.png`, `shots/review-deployment-life-1440x900-dark.png`,
`shots/review-deployment-life-right-1440x900-light.png`,
`shots/review-deployment-life-right-1440x900-dark.png`,
`shots/review-deployment-life-390x844-light.png`, `shots/review-deployment-guide-1440x900-light.png`.

## 1. Heuristics

| # | Heuristic | Verdict | Evidence |
|---|---|---|---|
| 1 | One next thing | partial | The ladder page's only link to the building blocks is at 3,129 px of 4,796 (3.5 screens down, under the animation, the stage table and the barrier table), and the page has no contents column (`docs/ladder.mdx:10`, `hide_table_of_contents: true`): `review-ladder-link-1440x900-light.png`. The navbar's Building blocks is in view the whole time, so the cost is scrolling, not a dead end. The layer map's first screen holds layers 10 to 8 only (`layer-of-workspace-1440x900-light-03.jpg`; SUF-003). Block pages and the catalogue name their next step. |
| 2 | State in words | partial | Every lifecycle on the routes ends in words, the rotating one too: "Ends in Failed, Refused, Stopped." (`deployment-ends-from-ladder-1440x900-light-09.jpg`), "Ends in Ended, Failed, Replaced, Skipped." (`trigger-block-lifecycle-1440x900-light-06.jpg`). The catalogue's active gate filter is still the chip's tint only, beside "gate 53" while 3 rows show (`gate-kpis-of-authority-1440x900-dark-04.jpg`; SUF-022). |
| 3 | Nothing required hidden | partial | At both gating viewports the Deployment lifecycle box clips Running, Degraded and Failed past its right edge, one of the three end states the card asks for (`deployment-ends-from-ladder-1440x900-light-09.jpg`, `review-deployment-life-right-1440x900-dark.png`; SUF-020). At 1024x768 the catalogue's status column is cut (`gate-kpis-of-authority-1024x768-dark-07.jpg`; SUF-006); at 390x844 the best value column (`best-variant-of-author-reviewer-390x844-dark-09.jpg`; SUF-007), the map's cards (`layer-of-workspace-390x844-dark-04.jpg`; SUF-009) and 7 of 9 Deployment states (`review-deployment-life-390x844-light.png`; SUF-007) are past the box edge. |
| 4 | Stable layout | not observed | No recording. See § 4. |
| 5 | Provenance of every value | pass | Every page links its source file in the header card (`best-variant-of-author-reviewer-1440x900-light-05.jpg`: `architectures/author-reviewer.yaml`; `review-deployment-guide-1440x900-light.png`: `docs/deployment.md`); every KPI row says "Source: design" or a paper id (`gate-kpis-of-authority-1440x900-dark-04.jpg`, `find-harness-kpis-1440x900-light-07.jpg`). The internal markers of SUF-021 are counted under 7. |
| 6 | Errors cheap | pass | A wrong filter is undone in one click (chips are toggles, `website/src/components/blocks/KpiCatalogue.tsx:87`, `aria-pressed`) or one select (`gate-kpis-of-authority-1440x900-dark-04.jpg`); a wrong page is one sidebar or breadcrumb click (`toolcall-lifecycle-390x844-dark-11.jpg`). From controls and source; not seen live. |
| 7 | Words the user can say | partial | Deployment's transition names run into each other: "refuse_on_ta" and "stop" read as one word, "refuse_on_target" lies over Translated and Realizing (`review-deployment-life-1440x900-light.png`): SUF-027 (new). "UNMAPPED: ... (consumer gap G15)" is still in the Firing table on the trigger-block-lifecycle route (`trigger-block-lifecycle-1440x900-light-06.jpg`; SUF-021). Map counts "ent cmd evt", now with a legend under the map (`layer-of-workspace-1440x900-light-03.jpg`; SUF-014). The TokenPrice row splits names after their underscore ("cache_ / read", `price-type-of-model-1440x900-light-09.jpg`), which is the between-words break that SUF-015 chose. |
| 8 | The reader's time respected | partial | The deployment block page opens with a 240-word paragraph before "Depends on" (`docs/blocks/9-composition/deployment.md:17`). The sidebar entry "Deployment" opens a 10,080-word guide with no link to the block (`review-deployment-guide-1440x900-light.png`; SUF-028, counted under 13). The map needs scrolls before the wanted card (SUF-003); the catalogue's sidebar entry is below the fold (SUF-012). Type links land on their row, which is marked (`price-type-of-model-1440x900-light-09.jpg`). |
| 9 | Keyboard and pointer parity | partial | Map cards highlight on focus as on hover (`website/src/components/blocks/BlockMap.tsx:126`), but a card's whole description is a `title` tooltip (`BlockMap.tsx:123`) and the hint says "Point at a block" (`BlockMap.tsx:164`; SUF-014). A lifecycle box that scrolls sideways is a focusable region (SUF-008, closed). Not seen live. |
| 10 | Recognition over recall | pass | The sidebar marks the open page and opens its group (`find-harness-kpis-1440x900-light-07.jpg`: 4 · agent > harness; `price-type-of-model-1440x900-light-09.jpg`: 2 · intelligence > model); the contents column marks the entity the reader jumped to (`deployment-ends-from-ladder-1440x900-light-09.jpg`: Deployment); the block select shows "6 · authority". |
| 11 | Calm by default | pass | The ladder animation waits for Play (`website/src/components/ladder/AgenticLadder.tsx:161`, `playing` starts false; the page says "Press play", `deployment-ends-from-ladder-390x844-dark-00.jpg`) and honours reduced motion (`AgenticLadder.tsx:18-27`). No banner, toast or alert in any frame of either contact sheet. From source and stills; motion not seen live. |
| 12 | One state vocabulary | partial | Status chips and cells now share words ("computed today", "computed and simulated", `gate-kpis-of-authority-1440x900-dark-04.jpg`; SUF-023 closed). But "Deployment" names three things: a guide titled "Deploying an architecture", the block "deployment" and its entity "Deployment"; on the block page the sidebar's "Deployment" and the contents column's "Deployment" lead to different pages (`deployment-ends-from-ladder-1440x900-light-09.jpg`): SUF-028 (new). |
| 13 | A wrong cue recovered in one action | fail | On the ladder page at 1440x900 the top-level sidebar entry "Deployment" matches the rotating card's word, and the block sits in the closed group "9 · composition" (`review-ladder-link-1440x900-light.png`). The entry opens the guide (`review-deployment-guide-1440x900-light.png`), whose article links no block page and never says "lifecycle". The site has no search; recovery is two actions, for a reader who knows the block exists: SUF-028 (new). SUF-012 (navbar "KPIs" against the catalogue) stays open. |
| 14 | Unmistakable end state | partial | The end states are said in words under every lifecycle, and the TokenPrice row is marked under the navbar (`price-type-of-model-1440x900-light-09.jpg`), "3 of 164 KPIs" stands over three rows (`gate-kpis-of-authority-1440x900-dark-04.jpg`). But in the rotating card's completion frame the diagram's own Failed node is cut at the box edge ("Faile", `deployment-ends-from-ladder-1440x900-light-09.jpg`, both themes), so the drawing and the sentence under it disagree on what is shown (SUF-020). |
| 15 | Readable in every theme; key data at 14 px | partial | Both contact sheets read in both themes; the "Ends in" line is 14 px, state names 12.5 px. Transition labels are 11 px and collide on three lifecycles of the deployment page (`review-deployment-life-1440x900-dark.png`; SUF-027, new). The catalogue's result count is still small and muted (`gate-kpis-of-authority-1440x900-dark-04.jpg`; SUF-025). |
| 16 | Focus follows the work | pass | A contents link lands its heading under the navbar and marks it in the contents column (`find-harness-kpis-1440x900-light-07.jpg`: KPIs; `toolcall-lifecycle-1440x900-dark-07.jpg`: ToolCall; `deployment-ends-from-ladder-1440x900-dark-09.jpg`: Deployment); the sidebar scrolls to the open page (`best-variant-of-author-reviewer-1440x900-light-05.jpg`: author-reviewer). |

## 2. Findings filed

| Id | Title | Severity | Class | Sessions | Cost |
|---|---|---|---|---|---|
| SUF-027 | In the Deployment lifecycle, transition names overlap each other and the states ("refuse_on_ta\|stop", "refuse_on_target" over Translated and Realizing) | S3 | layout | deployment-ends-from-ladder (rotating) | M |
| SUF-028 | The sidebar's "Deployment" opens a 10,080-word guide with no link to the deployment block or its lifecycle | S3 | affordance | deployment-ends-from-ladder (rotating; the bot does not take this cue) | S |

Cited, not filed again: SUF-003, SUF-006, SUF-007, SUF-008, SUF-009, SUF-012, SUF-014, SUF-015,
SUF-020, SUF-021, SUF-022, SUF-023, SUF-025.

Not filed: the ladder page's single link to the building blocks 3.5 screens down (heuristic 1),
because the navbar's Building blocks is one click away on every page. Side note for the card owner:
find-harness-kpis's truth names five KPIs and the harness page now says "7 KPIs" and lists more
(`find-harness-kpis-1440x900-light-07.jpg`); the five are among them.

## 3. Decision

No decision this round.

Decision: no view, the round holds no measured A and B to judge between.

## 4. Not observed

- 4 Stable layout: needs a recording of each run, or the layout shift of each step stored beside its frame. A local probe of this review (page load plus 0.8 s, 1440x900) measured a layout shift of 0 on the ladder, building blocks, deployment block, KPI catalogue and deployment guide pages, but it is not a recording and it saw no user action; record the runs next round.
- 6, 9, 11 and 13 got their verdicts from controls, source and stills only. A keyboard run through the map and the catalogue, a recording of the ladder's Play, and a person given the rotating card cold (does the reader take the sidebar's "Deployment"?) would confirm them.
