# S-04 heuristic review (L7)

5 pass, 9 partial, 0 fail (2 not observed)

Inputs: the completion frames of both contact sheets (8 scenarios x 5 viewports x 2 themes), the
26 per-run frames in `shots/`, the scenario cards, and the pages as committed (`git show HEAD:`).
The round has no recordings. Shots this review cut: `shots/review-gate-chips.png`,
`shots/review-map-card-clip.png`, `shots/review-trigger-unmapped.png`,
`shots/review-bestvariant-row-light.png` (crops of existing shots, nothing new captured).

## 1. Heuristics

| # | Heuristic | Verdict | Evidence |
|---|---|---|---|
| 1 | One next thing | partial | `layer-of-workspace-1440x900-light-03.jpg`: the map's first screen holds layers 10 to 8 only; the harness and question cards that five tasks need are further down (SUF-003). Block pages and the catalogue name their next step ("Filter by block, kind, status or gate ...", `gate-kpis-of-authority-1440x900-light-04.jpg`). |
| 2 | State in words | partial | Lifecycles end in words ("Ends in Completed, CouldNotRead, Denied, Failed", `toolcall-lifecycle-1440x900-light-07.jpg`); gate and status are words in every KPI row. The catalogue's active filters are a chip tint only, faint in dark (`review-gate-chips.png`): SUF-022. |
| 3 | Nothing required hidden | partial | Gating viewports show every task's truth, except the architecture card's count cut to "41 KP" (`review-map-card-clip.png`): SUF-024. On a phone the best value column of the marked places is past the box edge (`review-bestvariant-row-light.png`, 390x844; SUF-007), the catalogue's gate and status columns are cut (`gate-kpis-of-authority-390x844-dark-07.jpg`, SUF-006), the map's cards run off the box (`layer-of-workspace-390x844-dark-04.jpg`, SUF-009); card descriptions end in an ellipsis (SUF-014). |
| 4 | Stable layout | not observed | No recording. |
| 5 | Provenance of every value | pass | Every block and architecture page links its source file in the header card (`best-variant-of-author-reviewer-1440x900-dark-05.jpg`: `architectures/author-reviewer.yaml`); every KPI row carries "Source: design" or a paper id (`gate-kpis-of-authority-1440x900-light-04.jpg`); the search result names its experiment and links how the run was made. Exception filed under 7: SUF-021. |
| 6 | Errors cheap | pass | A wrong filter is undone in one click (chips are toggles, `aria-pressed`, `KpiCatalogue.tsx:82`) or one select; a wrong page is one sidebar or breadcrumb click (`toolcall-lifecycle-390x844-dark-11.jpg`: breadcrumbs). Not seen live. |
| 7 | Words the user can say | partial | "UNMAPPED: ... (consumer gap G15)" in the Firing table (`review-trigger-unmapped.png`): SUF-021. Card counts "ent cmd evt" (`layer-of-workspace-1440x900-light-03.jpg`; SUF-014, a legend under the map now spells them out); chip names fuse label and count (SUF-004). |
| 8 | The reader's time respected | partial | The map needs scrolls before the wanted card (SUF-003); the navbar's "KPIs" is not the catalogue and the catalogue's sidebar entry is not in view on its own page (`gate-kpis-of-authority-1440x900-light-04.jpg`, no active navbar item; SUF-012). Type links land on the row (`price-type-of-model-1440x900-light-09.jpg`). |
| 9 | Keyboard and pointer parity | partial | Map cards highlight their edges on focus as on hover (`BlockMap.tsx:124-127`), but the whole description is a `title` tooltip only, and the hint under the map says "Point at a block" (SUF-014). Not seen live. |
| 10 | Recognition over recall | pass | The sidebar marks the open page and opens its category (`find-harness-kpis-1440x900-light-07.jpg`: 4 · agent > harness); the contents column lists every entity, command and type; the phone has breadcrumbs (`toolcall-lifecycle-390x844-dark-11.jpg`); the block select shows "6 · authority". |
| 11 | Calm by default | not observed | No recording; the stills show no banner, toast or alert in any frame, but motion cannot be judged from them. |
| 12 | One state vocabulary | partial | Status chips "computed", "both" against cells "computed today", "computed and simulated" (`review-gate-chips.png`, `price-type-of-model-1440x900-light-09.jpg`): SUF-023. |
| 13 | A wrong cue recovered in one action | partial | No search on the site. Sidebar and navbar are on every page at 1440x900 and 1024x768; but a reader who follows the navbar's "KPIs" to find a block's KPIs finds no link to the catalogue in the page text (SUF-012). |
| 14 | Unmistakable end state | pass | The target is marked at gating viewports: TokenPrice row tinted under the navbar (`price-type-of-model-1440x900-light-09.jpg`), "Ends in ..." under each lifecycle (`trigger-block-lifecycle-1440x900-light-06.jpg`), "3 of 164 KPIs" over three rows (`gate-kpis-of-authority-1440x900-light-04.jpg`), best value column beside "as built" (`best-variant-of-author-reviewer-1440x900-dark-05.jpg`). Phone cuts are counted under 3. |
| 15 | Readable in every theme; key data at 14 px | partial | Both contact sheets read in both themes; KPI names, gate and status at 14 px. The catalogue's result count is 13.1 px muted (`blocks.css:252`, `gate-kpis-of-authority-1440x900-dark-04.jpg`): SUF-025. |
| 16 | Focus follows the work | pass | A contents link lands its heading under the navbar and marks it in the contents column (`find-harness-kpis-1440x900-light-07.jpg`: KPIs); the sidebar scrolls to the open page (`best-variant-of-author-reviewer-1440x900-dark-05.jpg`: author-reviewer). The catalogue's own sidebar entry is out of view (SUF-012, counted under 8). |

## 2. Findings filed

| Id | Title | Severity | Class | Sessions | Cost |
|---|---|---|---|---|---|
| SUF-021 | Block pages print "UNMAPPED: ..." and "(consumer gap G15)" to the reader, explained nowhere | S3 | copy | trigger-block-lifecycle | S |
| SUF-022 | The catalogue's active filters show only as a faint chip tint; chip counts ignore the other filters | S3 | cue | gate-kpis-of-authority | S |
| SUF-023 | Two status vocabularies: chips "computed", "both"; cells and block pages "computed today", "computed and simulated" | S3 | copy | gate-kpis-of-authority, find-harness-kpis, price-type-of-model | S |
| SUF-024 | The architecture card on the layer map cuts its count to "41 KP" at 1440x900 | S3 | layout | layer-of-workspace, find-harness-kpis, toolcall-lifecycle, trigger-block-lifecycle, what-question-depends-on, price-type-of-model | S |
| SUF-025 | The catalogue's result count "3 of 164 KPIs" is 13.1 px muted | S3 | layout | gate-kpis-of-authority | S |

Cited, not filed again: SUF-003, SUF-004, SUF-006, SUF-007, SUF-009, SUF-012, SUF-014.

## 3. Decision

No decision this round: the open decision (SUF-003, the layer map) has only A built and measured,
no B.

Decision: no view, the round holds no B of the layer map to judge against A.

## 4. Not observed

- 4 Stable layout: needs a recording of each run, or the layout shift of each step beside its frame; record next round.
- 11 Calm by default: needs a recording around page loads, the map's hover and focus highlight and the catalogue's re-sort, to see motion.
- 6 and 9 got verdicts from controls and source only; a recording of a keyboard run through the map and the catalogue would confirm them.
