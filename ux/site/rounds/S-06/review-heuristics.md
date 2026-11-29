# S-06 heuristic review

8 pass, 8 partial, 0 fail

Sources: the completion frames (`contact-light.jpg`, `contact-dark.jpg`, 28 shots in `shots/`), the
scenario cards, and the built site (`website/build`, served to Playwright from disk at 1440x900,
390x844, light and dark). The round has no recordings, so every verdict cites a screenshot or a
source line. Shots taken for this review are `shots/review-*.png`.

## 1. Heuristics

| # | heuristic | verdict | evidence |
|---|---|---|---|
| 1 | One next thing | partial | The ladder page names its next step in words ("Press play, or step with the arrow keys"), but its link to the building blocks is far down the page (SUF-029, open): `shots/review-ladder-top-1440x900-light.png`. Block pages end their task in place: `shots/toolcall-lifecycle-1440x900-light-07.jpg` |
| 2 | State in words | pass | Lifecycles say "Ends in Completed, CouldNotRead, Denied, Failed" under the diagram: `shots/toolcall-lifecycle-1440x900-light-07.jpg`; the catalogue says "3 of 164 KPIs  Filters: authority, gate": `shots/gate-kpis-of-authority-1440x900-light-04.jpg`; an empty result says "No KPI matches these filters.": `shots/review-kpi-empty-1440x900-light.png` |
| 3 | Nothing required hidden | partial | At 390x844 the "best value" column, the card's answer, is off the right edge of the Marked places table (a "More columns: swipe horizontally" hint is shown): `shots/best-variant-of-author-reviewer-390x844-dark-09.jpg` (SUF-007); the catalogue's status column is cut at 1024x768 and 768x1024: `shots/gate-kpis-of-authority-1024x768-dark-07.jpg`, `shots/gate-kpis-of-authority-768x1024-dark-04.jpg` (SUF-006); layer-map cards cut their descriptions: `shots/layer-of-workspace-1440x900-light-03.jpg` (SUF-014); on a phone the workspace card is off the map's box: `shots/layer-of-workspace-390x844-dark-04.jpg` (SUF-009) |
| 4 | Stable layout | pass | Probe of 9 pages (harness, deployment, question, trigger, model, KPI catalogue, blocks, author-reviewer, ladder) at 1440x900: layout shift 0.0 on load; no frame of either contact sheet shows a shifted region |
| 5 | Provenance of every value | partial | Each KPI row names its source ("source: research/2610.09995", "Source: design") and each page links its YAML: `shots/find-harness-kpis-1440x900-light-07.jpg`, `shots/gate-kpis-of-authority-1440x900-light-04.jpg`; the search result names its experiment: `shots/best-variant-of-author-reviewer-1440x900-light-05.jpg`. Internal markers still print on the built trigger page: docs/blocks/7-collaboration/trigger.md:92, :94 at HEAD de16166 ("UNMAPPED: …", "consumer gap G15") (SUF-021; the working tree replaces them, not yet built) |
| 6 | Errors cheap | pass | A filter that matches nothing shows "No KPI matches these filters." and one Clear button: `shots/review-kpi-empty-1440x900-light.png`; a wrong path shows "Page not found" with two links back and the navbar: `shots/review-404-1440x900-light.png` |
| 7 | Words the user can say | partial | Layer-map counts read "ent", "cmd", "evt": `shots/layer-of-workspace-1440x900-light-03.jpg` (SUF-014); Deployment labels run into each other ("refuse_on_target" crossed by an edge): `shots/deployment-ends-from-ladder-1440x900-light-10.jpg` (SUF-027). Field names break only at `_` by design ("cache_ / read"): `shots/price-type-of-model-1440x900-light-09.jpg` |
| 8 | The reader's time respected | partial | The harness contents list is 31 entries; open on a phone it is 838 px high and KPIs is below the screen: `shots/review-phone-toc-390x844-dark.png` (SUF-032); the ladder's link to the blocks (SUF-029) and the tall layer map (SUF-003) stay open |
| 9 | Keyboard and pointer parity | partial | Chips are buttons with `aria-pressed` and a 2 px focus outline; the block select is reached by Tab. Harness KPIs: one click on the contents column, 30 key presses with the skip link (probe; SUF-032) |
| 10 | Recognition over recall | pass | Breadcrumbs name layer and block: `shots/find-harness-kpis-390x844-dark-11.jpg`; the type link lands on a marked TokenPrice row: `shots/price-type-of-model-1440x900-light-09.jpg`; Depends on names each block's layer: `shots/what-question-depends-on-1440x900-light-05.jpg` |
| 11 | Calm by default | pass | No animation runs after load on the 9 pages probed, the ladder included (it waits for Play; 0 with reduced motion too): `shots/review-ladder-top-1440x900-light.png` |
| 12 | One state vocabulary | pass | KPI statuses read the same in the chips, the catalogue cells and the block pages ("computed today", "computed and simulated", "planned"): `shots/gate-kpis-of-authority-1440x900-light-04.jpg`, `shots/price-type-of-model-1440x900-light-09.jpg`, `shots/find-harness-kpis-1440x900-light-07.jpg` |
| 13 | A wrong cue recovered in one action | pass | A wrong path recovers in one click ("Go to the documentation", "Back to the home page", navbar): `shots/review-404-1440x900-light.png`; a filter recovers with Clear: `shots/review-kpi-empty-1440x900-light.png`. The site has no search box (adapter), so a wrong search was not tried |
| 14 | Unmistakable end state | pass | Every completion frame shows the card's truth in view: "Ends in Failed, Refused, Stopped" (`shots/deployment-ends-from-ladder-1440x900-light-10.jpg`), the marked TokenPrice row (`shots/price-type-of-model-1440x900-light-09.jpg`), "3 of 164 KPIs" (`shots/gate-kpis-of-authority-1440x900-light-04.jpg`), Depends on (`shots/what-question-depends-on-1440x900-light-05.jpg`) |
| 15 | Readable in every theme; key data at 14 px | partial | Both themes read in every frame (`contact-dark.jpg`). Lifecycle state names are 12.5 px and transition names 11 px muted: website/src/components/blocks/blocks.css:227, :231; `shots/trigger-block-lifecycle-1440x900-light-06.jpg` (SUF-030) |
| 16 | Focus follows the work | partial | The contents column marks the section in view (ToolCall, Firing, Deployment, Depends on): `shots/toolcall-lifecycle-1440x900-light-07.jpg`. The sidebar's current page is below the fold on deployment (1,012 px), trigger (973), question (940) and author-reviewer (1,183) at 1440x900: `shots/deployment-ends-from-ladder-1440x900-light-10.jpg` (SUF-031); the KPI catalogue case is SUF-012 |

## 2. Findings filed

| id | title | severity | class | sessions | cost |
|---|---|---|---|---|---|
| SUF-030 | Lifecycle diagrams draw state names at 12.5 px and transition names at 11 px muted, under the 14 px of key data | S3 | cue | toolcall-lifecycle, trigger-block-lifecycle, deployment-ends-from-ladder | S |
| SUF-031 | On block and architecture pages at 1440x900 the sidebar's current page is below the fold, under the always-open "Using agenticspec" group | S3 | affordance | deployment-ends-from-ladder, what-question-depends-on, trigger-block-lifecycle, best-variant-of-author-reviewer | S |
| SUF-032 | Block pages list 28 to 37 contents entries: on a phone the open list fills the screen, by keyboard the harness KPIs take 30 key presses | S3 | affordance | find-harness-kpis, toolcall-lifecycle, trigger-block-lifecycle, what-question-depends-on, deployment-ends-from-ladder | M |

Cited, not filed again: SUF-003, SUF-006, SUF-007, SUF-009, SUF-012, SUF-014, SUF-021, SUF-027,
SUF-029 (all still seen this round).

## 3. Decision

No decision this round.

Decision: no view, the round dir holds no measured A and B pair.

## 4. Not observed

None of the 16 lack evidence. Two are judged on thinner evidence than the rest:

- 9 (keyboard parity) and 4 (stable layout) rest on probes of the built site, not on the round's own
  runs; a keyboard route of each card in the round (key presses per card) would show them next
  round.
- 13 has no search to judge: the site has no search box (adapter `search: null`). If a search is
  added, a misspelled block name and its recovery would show it.
