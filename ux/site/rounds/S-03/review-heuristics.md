# S-03 heuristic review

4 pass, 8 partial, 1 fail (3 not observed)

Reviewer inputs: shots/ (contact-light.jpg, contact-dark.jpg and the 22 per-scenario frames), the
scenario cards, adapter.json, heuristics.md, the generated pages (docs/blocks/**,
docs/architectures/**, docs/kpis-catalogue.md) and the built HTML and CSS in website/build/. Per the
round's brief I did not read report.md or round.json, served nothing and ran nothing. The round has
no recordings, so heuristics that need one have no verdict here. One extra image:
shots/review-toolcall-1024x768-light-crop.png, a 3x crop of contact-light.jpg. Verdicts are for
the gating viewports (1440x900, 1280x800) unless a row names another viewport. Open SUF records
are cited, not filed again.

Note on the evidence: the phone frames find-harness-kpis-390x844-dark-11.jpg,
toolcall-lifecycle-390x844-dark-11.jpg and trigger-block-lifecycle-390x844-dark-10.jpg show the
top of the page (breadcrumb, header, lede), while the phone tiles of the contact sheets show the
target. I judged completion from the contact sheets. The report reviewer should check which frame
is the completion frame.

## 1. Heuristics

| # | heuristic | verdict | evidence |
|---|---|---|---|
| 1 | One next thing | partial | The architecture page now opens its contents list with "Search result", and one jump puts the result and the marked-places table in the first screen: best-variant-of-author-reviewer-1440x900-light-05.jpg. The layer map still shows only layers 10 to 8 in its first screen: layer-of-workspace-1440x900-light-03.jpg (SUF-003). |
| 2 | State in words | partial | The catalogue says "3 of 164 KPIs", the pressed chip is tinted, and the gate pill and the status are words ("gate", "planned"): gate-kpis-of-authority-1440x900-light-04.jpg. A lifecycle's end states are only a double border, with no words on screen: toolcall-lifecycle-1440x900-light-07.jpg, trigger-block-lifecycle-1440x900-dark-07.jpg (SUF-017). |
| 3 | Nothing required hidden | partial | Map card text is cut ("committed architectur…") and the architecture card's count is clipped to "41 KP": layer-of-workspace-1440x900-light-03.jpg (SUF-014). Below the gating widths tables cut a column: the status column at 1024x768 (gate-kpis-of-authority-1024x768-dark-15.jpg, SUF-006), the best value at 390x844 behind a "swipe horizontally" hint (best-variant-of-author-reviewer-390x844-dark-09.jpg, SUF-007). Type links: by the CSS the target row lands about 15 px under the 73.6 px navbar (scroll-padding-top 6rem), so it is not covered (SUF-018 for the evidence). |
| 4 | Stable layout | not observed | Stills only; no recording, and the brief excludes report.md and round.json, which carry the layout-shift score. |
| 5 | Provenance of every value | partial | KPI rows give "How: …" and "Source: …" (gate-kpis-of-authority-1440x900-light-04.jpg); block pages link their YAML (trigger-block-lifecycle-390x844-dark-10.jpg: blocks/7-collaboration/trigger.yaml); the architecture text cites papers (best-variant-of-author-reviewer-1440x900-light-05.jpg). The Building blocks page says both 21 and 24 blocks in one screen: layer-of-workspace-1440x900-light-03.jpg (SUF-016). |
| 6 | Errors cheap | not observed | No error state, 404 or empty search was captured this round. |
| 7 | Words the user can say | fail | Type names break mid-word at 1440x900 in both themes, "option / al / timesta / mp" and "HarnessSess / ionId", and at 1024x768 in 5-character pieces: trigger-block-lifecycle-1440x900-dark-07.jpg, toolcall-lifecycle-1440x900-light-07.jpg, review-toolcall-1024x768-light-crop.png (SUF-015, S2). Map counts read "ent / cmd / evt" (SUF-014); the diagram title reads "LIFECYCLE OF TOOLCALL" (SUF-017). |
| 8 | The reader's time respected | partial | The best variant is one contents jump away (best-variant-of-author-reviewer-1440x900-light-05.jpg; SUF-002 holds) and the authority gates take two controls (gate-kpis-of-authority-1440x900-light-04.jpg). The map still costs scrolls (SUF-003), and every field table above a target has to be read through broken type names (SUF-015). |
| 9 | Keyboard and pointer parity | not observed | No keyboard run was captured. The only sign: the phone table hint offers "or focus the table" (best-variant-of-author-reviewer-390x844-dark-09.jpg), and the built CSS has a focus-visible outline on `.b10x-table-wrap`. |
| 10 | Recognition over recall | pass | The sidebar opens the current layer and highlights the page, and the contents column marks its entry (toolcall-lifecycle-1440x900-light-07.jpg: "harness" under "4 · agent", "ToolCall"). The phone has breadcrumbs (find-harness-kpis-390x844-dark-11.jpg). Type links are underlined code and primitives are not ("Verdict", "Content" vs "optional", "string": toolcall-lifecycle-1440x900-light-07.jpg). |
| 11 | Calm by default | pass | No banner, popup or toast in any of the 70 tiles of contact-light.jpg and contact-dark.jpg. Motion not recorded (§ 4). |
| 12 | One state vocabulary | partial | Status words agree between the catalogue and the block pages ("planned", "computed today": find-harness-kpis-1440x900-light-07.jpg, gate-kpis-of-authority-1440x900-light-04.jpg). No navbar item is active on the catalogue while "KPIs" names another page (gate-kpis-of-authority-1440x900-light-04.jpg; SUF-012). The blocks page gives 21, 24 and "1 of 13" (SUF-016). |
| 13 | A wrong cue recovered in one action | pass | Breadcrumbs on every block page at 390x844 (trigger-block-lifecycle-390x844-dark-10.jpg). The open menu at 768x1024 offers "Back to main menu" and its links now sit inside the drawer (best-variant-of-author-reviewer-768x1024-dark-02.jpg; the site title is still cut, SUF-011). A type link is a hash link, so Back returns from it (built HTML, `href=#type-tokenprice`). |
| 14 | Unmistakable end state | pass | All 14 gating tiles of each contact sheet end with the target in view and its truth readable: the KPIs heading of harness, "3 of 164 KPIs", the marked places with "strict" and "14", the Depends on list (channel, work, delegation, shared), both lifecycles with their end states. At 1024x768 "CouldNotRead" is clipped at the frame's right edge (review-toolcall-1024x768-light-crop.png; SUF-007). |
| 15 | Readable in every theme; key data at 14 px or more | partial | Both themes are legible in every tile of contact-light.jpg and contact-dark.jpg. Table text is 14 px (blocks.css lines 84-86, 0.875rem; SUF-013 closed). Readability of the type column fails (SUF-015). |
| 16 | Focus follows the work | partial | Contents jumps land the heading under the navbar with the end of the section above it in view: find-harness-kpis-1440x900-light-07.jpg (KPIs), what-question-depends-on-1440x900-light-05.jpg (Depends on). A type jump lands its row just under the navbar by the CSS, but nothing marks the row (built CSS has no `:target` rule; SUF-018). On the map the target card needs scrolls (SUF-003). |

## 2. Findings filed

| id | title | severity | class | sessions | cost |
|---|---|---|---|---|---|
| SUF-015 | Type names in the tables of block pages break mid-word at every width, the gating ones included: "option / al / timesta / mp", "HarnessSess / ionId" | S2 | copy | toolcall-lifecycle, trigger-block-lifecycle, find-harness-kpis, what-question-depends-on (all viewports); price-type-of-model | S |
| SUF-016 | The Building blocks page gives three counts in its first screen: "21 blocks", "24 blocks" and "1 of 13" | S3 | copy | layer-of-workspace; passed by find-harness-kpis, toolcall-lifecycle, trigger-block-lifecycle, what-question-depends-on | S |
| SUF-017 | A lifecycle diagram marks its end states only by a double border; the words "ends in ..." are in the aria-label alone | S3 | cue | toolcall-lifecycle, trigger-block-lifecycle | S |
| SUF-018 | A type link lands its row just under the navbar, but the row is not marked as the target | S3 | cue | price-type-of-model (not run in S-03); every block page with a type link | S |

Cited, not filed again: SUF-003, SUF-006, SUF-007, SUF-011, SUF-012, SUF-014 (the clipped "41 KP"
is the same card that is too small for its text). In best-variant-of-author-reviewer-768x1024-dark-02.jpg
the drawer's links fit, which suggests SUF-010 is fixed. Not judged further: the frame does not
show every link.

## 3. Decision

No decision this round. Decision: no view, no design decision is open in S-03 and the round holds no A and B measurements.

## 4. Not observed

- Heuristic 4 (stable layout): needs a recording or the layout-shift metric. A recording of each
  run, or the reviewer's leave to read round.json, would show it.
- Heuristic 6 (errors cheap): a scenario that ends in the 404 page, or a catalogue search with no
  result, would show the empty and error states.
- Heuristic 9 (keyboard parity): keyboard runs take no screenshots. A frame at each keyboard step,
  or the key-press count of the keyboard gate, would show it.
- Heuristic 11 (motion): stills only. A recording of a theme toggle, a filter click and a sidebar
  expand would show transitions and `prefers-reduced-motion`.
- The type jump (heuristics 3, 10, 16) was judged from the HTML and CSS only.
  price-type-of-model has a card (ux/site/scenarios/price-type-of-model) but is not in
  adapter.json "scenarios", so no run or frame exists. Adding it would show the landing and the
  row's state.
- Heuristics 13 and 16 on search: the site has no search (adapter.json "search": null).
