---
format: aep.planning-md/3
id: story:render-model-vue
kind: story
status: archived
title: The architecture page of sim render as a Vue 3 component over the render model
relations:
- decomposes: epic:view-layer
- informed_by: story:views-package
- informed_by: story:render-page-model
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/agenticspec-render/schema
- confidence: cited
  path: ui
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:11:08Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "rejected", at: "2026-11-29T23:40:36Z", actor: "human:operator", revision: 7}
- {from: "rejected", to: "archived", at: "2026-11-29T23:40:36Z", actor: "human:operator", revision: 8}
---
## Problem

R159 (the owner, through an adopter's session, 2026-11-30): an adopter that builds its own operator
pages wants to show the architecture page of `agenticspec sim render` inside its Vue app. Today that
page exists only as the HTML that `agenticspec_render::page::render` writes from the render model
`agenticspec-render-model/1` (`crates/agenticspec-render/src/page.rs`, schema
`crates/agenticspec-render/schema/render-model.schema.json`). The Vue package of
`story:views-package` holds the panels, not this graph. cloudspec has the same request for its
`render html` and may build on this package.

## Outcome

A Vue 3 component, in the versioned Vue package of `story:views-package`, takes a render model
(`agenticspec-render-model/1` JSON) as its one input and draws the same bands, parts, links and
details as the HTML page of `sim render`. It fetches no data itself; the host passes the model and
receives selection through DOM events, as the panels do. Its API names no agenticspec term beyond
the render model, which names none either, so cloudspec can pass its own render model through it.

## Acceptance

A page mounts the component over the render model of `architectures/workstation.yaml` and shows the
same parts and links as `agenticspec sim render` of that document; a test compares the counts of
parts, links and bands of both. The test runs under 60 s, inside the step's 120 s.

## Superseded

Dropped on the owner's decision (2026-11-30): the generic graph renderer is built once as a web
component any host mounts, in metaspec (its story graph-renderer-embed), and agenticspec's
renderer moves there per metaspec's design.
