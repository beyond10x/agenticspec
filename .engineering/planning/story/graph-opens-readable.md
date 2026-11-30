---
format: aep.planning-md/3
id: story:graph-opens-readable
kind: story
status: proposed
title: A large architecture graph opens at a readable zoom, with Fit as a button
relations:
- decomposes: epic:docs-site
- informed_by: story:large-graph-view
- informed_by: story:render-bands-and-panels
scope:
- confidence: cited
  path: crates/agenticspec-render/assets/page.js
- confidence: cited
  path: crates/agenticspec-render/src/page.rs
- confidence: cited
  path: crates/agenticspec-render/tests
- confidence: cited
  path: website/e2e
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:44Z", actor: "human:operator", revision: 2}
---
## Problem

R157 (adopter's R22, G23): an adopter modelling an operations setup, read against main 658f9d7. A
37-part graph should open at a zoom where labels are readable, with Fit as a button. The page opens
it fitted: `data-initial="fit"` (`crates/agenticspec-render/src/page.rs:909`, `:924`), so a large
graph opens shrunk. `story:large-graph-view` opened a wide graph at its natural size;
`story:render-bands-and-panels` made the first view fitted.

## Outcome

The graph opens at its natural size, or at a zoom no lower than a stated minimum (for example
0.75); Fit stays a button.

## Acceptance

- The existing 37-part browser test opens at a zoom at or above the minimum, and Fit still fits.
- A small graph that fits the card opens as today.
- `task check:site` passes; browser tests through `slot npx playwright test --workers=2`, no test
  over 60 s, the test step within 120 s.
