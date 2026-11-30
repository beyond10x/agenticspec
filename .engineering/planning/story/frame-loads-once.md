---
format: aep.planning-md/3
id: story:frame-loads-once
kind: story
status: draft
title: A docs page with an architecture loads its frame once
scope:
- confidence: inferred
  path: website/src/components/ArchitectureFrame.tsx
revision: 2
---
## Problem

A docs page that shows an architecture loads its frame twice for a reader in light mode. The built
page names the frame `…/architectures/<name>?theme=dark` (for example
`website/build/docs/architectures/solo/index.html`); once the page's scripts run,
`ArchitectureFrame.tsx` builds `${base}?theme=${colorMode}` and the frame loads again at
`?theme=light`. Docusaurus's default colour mode is light and the site config sets none, yet the
built HTML says dark; why is not known.

Found in batch r: the graph tests of `website/e2e/graph.spec.ts` evaluated in the first document
and failed under load when the second replaced it. The test helper now waits for the light
document (commit 062508c0); the double load itself is unchanged.

## Outcome

A docs page with an architecture loads its frame once in either colour mode: the built HTML names
the theme the page will use, or the frame is not given a URL until the colour mode is known.

## Acceptance

1. A Playwright test loads a docs architecture page in light and in dark mode and counts the frame's
   document loads: 1 each.
2. `website/e2e/graph.spec.ts` and `website/e2e/frames.ts` keep passing; `task check:site` passes.
3. The test step: no test over 60 s, the step within 120 s.
