# S-03 report, measured after the change set

The round command run again after the change set of triage.md; its numbers are the S-03 row of trend.md. report.md, round.json and shots/ are the measurement before the change set that the two reviews read; the shots of this run are not kept, so the images named below are not these frames.

Date 2026-11-29. Site at commit e67e964 with uncommitted changes in website/, docs/ or ux/site/, built into website/build. Written by ux/site/round.sh.

## Levels

- This report: L2 layout contract and axe-core at every moment, L3 screen-only user, on every docs task, viewport and theme; and a sweep of every page of the sitemap in both themes (axe-core, the layout contract at every viewport, console errors, the embedded architecture frames).
- Outside it: the gates run in `task check:site`; L7, the two review agents, write review-heuristics.md and review-report.md after this report.
- Not run: L0 (the site has no guidance cue), L1 (no unit tests of the site components), L4 and L5 (paid levels), L6 and L8 (people).
- So: no survey, no recordings of people, no probe misses. Each run's recording is its screenshots and the bot's log in round.json.

Docs tasks: find-harness-kpis, layer-of-workspace, gate-kpis-of-authority, what-question-depends-on, best-variant-of-author-reviewer, toolcall-lifecycle, trigger-block-lifecycle, price-type-of-model; anchors find-harness-kpis and layer-of-workspace.

## Gates at the gating viewports

- 32 of 32 runs pass: complete and clean.
- 32 of 32 runs complete: the target in view and right.
- 32 of 32 runs are clean: no layout or axe problem at any moment.

| task | viewport | theme | completion | right | distinct problems | bot |
|---|---|---|---|---|---|---|
| best-variant-of-author-reviewer | 1440x900 | dark | glance 1 | yes | 0 | done |
| best-variant-of-author-reviewer | 1440x900 | light | glance 1 | yes | 0 | done |
| best-variant-of-author-reviewer | 1280x800 | dark | glance 1 | yes | 0 | done |
| best-variant-of-author-reviewer | 1280x800 | light | glance 1 | yes | 0 | done |
| find-harness-kpis | 1440x900 | dark | glance 1 | yes | 0 | done |
| find-harness-kpis | 1440x900 | light | glance 1 | yes | 0 | done |
| find-harness-kpis | 1280x800 | dark | glance 1 | yes | 0 | done |
| find-harness-kpis | 1280x800 | light | glance 1 | yes | 0 | done |
| gate-kpis-of-authority | 1440x900 | dark | glance 1 | yes | 0 | done |
| gate-kpis-of-authority | 1440x900 | light | glance 1 | yes | 0 | done |
| gate-kpis-of-authority | 1280x800 | dark | glance 1 | yes | 0 | done |
| gate-kpis-of-authority | 1280x800 | light | glance 1 | yes | 0 | done |
| layer-of-workspace | 1440x900 | dark | glance 1 | yes | 0 | done |
| layer-of-workspace | 1440x900 | light | glance 1 | yes | 0 | done |
| layer-of-workspace | 1280x800 | dark | glance 1 | yes | 0 | done |
| layer-of-workspace | 1280x800 | light | glance 1 | yes | 0 | done |
| price-type-of-model | 1440x900 | dark | glance 1 | yes | 0 | done |
| price-type-of-model | 1440x900 | light | glance 1 | yes | 0 | done |
| price-type-of-model | 1280x800 | dark | glance 1 | yes | 0 | done |
| price-type-of-model | 1280x800 | light | glance 1 | yes | 0 | done |
| toolcall-lifecycle | 1440x900 | dark | glance 1 | yes | 0 | done |
| toolcall-lifecycle | 1440x900 | light | glance 1 | yes | 0 | done |
| toolcall-lifecycle | 1280x800 | dark | glance 1 | yes | 0 | done |
| toolcall-lifecycle | 1280x800 | light | glance 1 | yes | 0 | done |
| trigger-block-lifecycle | 1440x900 | dark | glance 1 | yes | 0 | done |
| trigger-block-lifecycle | 1440x900 | light | glance 1 | yes | 0 | done |
| trigger-block-lifecycle | 1280x800 | dark | glance 1 | yes | 0 | done |
| trigger-block-lifecycle | 1280x800 | light | glance 1 | yes | 0 | done |
| what-question-depends-on | 1440x900 | dark | glance 1 | yes | 0 | done |
| what-question-depends-on | 1440x900 | light | glance 1 | yes | 0 | done |
| what-question-depends-on | 1280x800 | dark | glance 1 | yes | 0 | done |
| what-question-depends-on | 1280x800 | light | glance 1 | yes | 0 | done |

## Measured-only viewports (not gated)

- 18 of 48 runs pass.
- 38 of 48 runs complete.
- 18 of 48 runs are clean.

| task | viewport | theme | completion | right | distinct problems | bot |
|---|---|---|---|---|---|---|
| best-variant-of-author-reviewer | 1024x768 | dark | glance 1 | yes | 2 | done |
| best-variant-of-author-reviewer | 1024x768 | light | glance 1 | yes | 2 | done |
| best-variant-of-author-reviewer | 768x1024 | dark | glance 1 | yes | 0 | done |
| best-variant-of-author-reviewer | 768x1024 | light | glance 1 | yes | 0 | done |
| best-variant-of-author-reviewer | 390x844 | dark | glance 2 | yes | 2 | the target is not fully in view and not covered (glance 2) |
| best-variant-of-author-reviewer | 390x844 | light | glance 2 | yes | 2 | the target is not fully in view and not covered (glance 2) |
| find-harness-kpis | 1024x768 | dark | glance 1 | yes | 2 | done |
| find-harness-kpis | 1024x768 | light | glance 1 | yes | 2 | done |
| find-harness-kpis | 768x1024 | dark | glance 1 | yes | 0 | done |
| find-harness-kpis | 768x1024 | light | glance 1 | yes | 0 | done |
| find-harness-kpis | 390x844 | dark | glance 1 | yes | 4 | done |
| find-harness-kpis | 390x844 | light | glance 1 | yes | 4 | done |
| gate-kpis-of-authority | 1024x768 | dark | glance 2 | yes | 1 | the target is not fully in view and not covered (glance 2) |
| gate-kpis-of-authority | 1024x768 | light | glance 2 | yes | 1 | the target is not fully in view and not covered (glance 2) |
| gate-kpis-of-authority | 768x1024 | dark | glance 2 | yes | 1 | the target is not fully in view and not covered (glance 2) |
| gate-kpis-of-authority | 768x1024 | light | glance 2 | yes | 1 | the target is not fully in view and not covered (glance 2) |
| gate-kpis-of-authority | 390x844 | dark | glance 2 | yes | 1 | the target is not fully in view and not covered (glance 2) |
| gate-kpis-of-authority | 390x844 | light | glance 2 | yes | 1 | the target is not fully in view and not covered (glance 2) |
| layer-of-workspace | 1024x768 | dark | glance 1 | yes | 0 | done |
| layer-of-workspace | 1024x768 | light | glance 1 | yes | 0 | done |
| layer-of-workspace | 768x1024 | dark | glance 1 | yes | 0 | done |
| layer-of-workspace | 768x1024 | light | glance 1 | yes | 0 | done |
| layer-of-workspace | 390x844 | dark | glance 2 | yes | 2 | the target is not fully in view and not covered (glance 2) |
| layer-of-workspace | 390x844 | light | glance 2 | yes | 2 | the target is not fully in view and not covered (glance 2) |
| price-type-of-model | 1024x768 | dark | glance 1 | yes | 0 | done |
| price-type-of-model | 1024x768 | light | glance 1 | yes | 0 | done |
| price-type-of-model | 768x1024 | dark | glance 1 | yes | 0 | done |
| price-type-of-model | 768x1024 | light | glance 1 | yes | 0 | done |
| price-type-of-model | 390x844 | dark | glance 1 | yes | 3 | done |
| price-type-of-model | 390x844 | light | glance 1 | yes | 3 | done |
| toolcall-lifecycle | 1024x768 | dark | glance 1 | yes | 2 | done |
| toolcall-lifecycle | 1024x768 | light | glance 1 | yes | 2 | done |
| toolcall-lifecycle | 768x1024 | dark | glance 1 | yes | 0 | done |
| toolcall-lifecycle | 768x1024 | light | glance 1 | yes | 0 | done |
| toolcall-lifecycle | 390x844 | dark | glance 1 | yes | 4 | done |
| toolcall-lifecycle | 390x844 | light | glance 1 | yes | 4 | done |
| trigger-block-lifecycle | 1024x768 | dark | glance 1 | yes | 1 | done |
| trigger-block-lifecycle | 1024x768 | light | glance 1 | yes | 1 | done |
| trigger-block-lifecycle | 768x1024 | dark | glance 1 | yes | 0 | done |
| trigger-block-lifecycle | 768x1024 | light | glance 1 | yes | 0 | done |
| trigger-block-lifecycle | 390x844 | dark | glance 1 | yes | 4 | done |
| trigger-block-lifecycle | 390x844 | light | glance 1 | yes | 4 | done |
| what-question-depends-on | 1024x768 | dark | glance 1 | yes | 1 | done |
| what-question-depends-on | 1024x768 | light | glance 1 | yes | 1 | done |
| what-question-depends-on | 768x1024 | dark | glance 1 | yes | 0 | done |
| what-question-depends-on | 768x1024 | light | glance 1 | yes | 0 | done |
| what-question-depends-on | 390x844 | dark | glance 1 | yes | 4 | done |
| what-question-depends-on | 390x844 | light | glance 1 | yes | 4 | done |

## Problems seen in the task runs

12 distinct problems (page and problem).

- /docs/kpis-catalogue: scrolls sideways in its box: div.as-kpis__scroll (6: 1024x768 dark (measured), 1024x768 light (measured), 390x844 dark (measured), 390x844 light (measured), 768x1024 dark (measured), 768x1024 light (measured))
- /docs/architectures: scrolls sideways in its box: div.b10x-table-wrap (4: 1024x768 dark (measured), 1024x768 light (measured), 390x844 dark (measured), 390x844 light (measured))
- /docs/architectures/author-reviewer: scrolls sideways in its box: div.b10x-table-wrap (4: 1024x768 dark (measured), 1024x768 light (measured), 390x844 dark (measured), 390x844 light (measured))
- /docs/blocks/4-agent/harness: scrolls sideways in its box: div.as-life__frame (4: 1024x768 dark (measured), 1024x768 light (measured), 390x844 dark (measured), 390x844 light (measured))
- /docs/blocks/4-agent/harness: scrolls sideways in its box: div.b10x-table-wrap (4: 1024x768 dark (measured), 1024x768 light (measured), 390x844 dark (measured), 390x844 light (measured))
- /docs/blocks/7-collaboration/question: scrolls sideways in its box: div.b10x-table-wrap (4: 1024x768 dark (measured), 1024x768 light (measured), 390x844 dark (measured), 390x844 light (measured))
- /docs/blocks/7-collaboration/trigger: scrolls sideways in its box: div.b10x-table-wrap (4: 1024x768 dark (measured), 1024x768 light (measured), 390x844 dark (measured), 390x844 light (measured))
- /docs/blocks: scrolls sideways in its box: div.as-map__frame (2: 390x844 dark (measured), 390x844 light (measured))
- /docs/blocks: scrolls sideways in its box: div.b10x-table-wrap (2: 390x844 dark (measured), 390x844 light (measured))
- /docs/blocks/2-intelligence/model: scrolls sideways in its box: div.b10x-table-wrap (2: 390x844 dark (measured), 390x844 light (measured))
- /docs/blocks/7-collaboration/question: scrolls sideways in its box: div.as-life__frame (2: 390x844 dark (measured), 390x844 light (measured))
- /docs/blocks/7-collaboration/trigger: scrolls sideways in its box: div.as-life__frame (2: 390x844 dark (measured), 390x844 light (measured))

## Page sweep

75 pages of the sitemap, each in light and dark.

### axe-core, serious and critical, by rule

At 1440x900, 1280x800, 1024x768, 768x1024, 390x844, in light and dark.

none

### Layout, by viewport (light theme)

- 1440x900 (gating): 3 page(s)
  - /docs/blocks/9-composition/deployment: scrolls sideways in its box: div.as-life__frame (1066 > 821)
  - /docs/catalog: scrolls sideways in its box: div.as-kpis__scroll (1712 > 821)
  - /docs/scenarios: scrolls sideways in its box: div.b10x-table-wrap (920 > 823)
- 1280x800 (gating): 3 page(s)
  - /docs/blocks/9-composition/deployment: scrolls sideways in its box: div.as-life__frame (1066 > 701)
  - /docs/catalog: scrolls sideways in its box: div.as-kpis__scroll (1712 > 701)
  - /docs/scenarios: scrolls sideways in its box: div.b10x-table-wrap (920 > 703)
- 1024x768 (measured): 54 page(s)
  - /docs/architectures: scrolls sideways in its box: div.b10x-table-wrap (716 > 692)
  - /docs/architectures/author-reviewer: scrolls sideways in its box: div.b10x-table-wrap (605 > 511); scrolls sideways in its box: div.b10x-table-wrap (607 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511); and 1 more
  - /docs/architectures/console: scrolls sideways in its box: div.b10x-table-wrap (598 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511)
  - /docs/architectures/handoff: scrolls sideways in its box: div.b10x-table-wrap (598 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511)
  - /docs/architectures/orchestrator-workers: scrolls sideways in its box: div.b10x-table-wrap (529 > 511); scrolls sideways in its box: div.b10x-table-wrap (598 > 511); scrolls sideways in its box: div.b10x-table-wrap (607 > 511); and 2 more
  - /docs/architectures/parallel-unaware: scrolls sideways in its box: div.b10x-table-wrap (598 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511)
  - /docs/architectures/planner-executor: scrolls sideways in its box: div.b10x-table-wrap (625 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511)
  - /docs/architectures/scheduled-loops: scrolls sideways in its box: div.b10x-table-wrap (600 > 511); scrolls sideways in its box: div.b10x-table-wrap (598 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511); and 1 more
  - /docs/architectures/scope-partition: scrolls sideways in its box: div.b10x-table-wrap (599 > 511); scrolls sideways in its box: div.b10x-table-wrap (607 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511); and 1 more
  - /docs/architectures/shared-board: scrolls sideways in its box: div.b10x-table-wrap (641 > 511); scrolls sideways in its box: div.b10x-table-wrap (625 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511); and 1 more
  - /docs/architectures/solo: scrolls sideways in its box: div.b10x-table-wrap (598 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511)
  - /docs/architectures/team-with-console: scrolls sideways in its box: div.b10x-table-wrap (598 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511)
  - /docs/architectures/workstation: scrolls sideways in its box: div.b10x-table-wrap (530 > 511); scrolls sideways in its box: div.b10x-table-wrap (607 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511); and 1 more
  - /docs/architectures/workstation-ingress: scrolls sideways in its box: div.b10x-table-wrap (607 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511)
  - /docs/blocks/1-principals/delegation: scrolls sideways in its box: div.b10x-table-wrap (581 > 511)
  - /docs/blocks/1-principals/principal: scrolls sideways in its box: div.b10x-table-wrap (626 > 511)
  - /docs/blocks/10-evaluation/experiment: scrolls sideways in its box: div.b10x-table-wrap (563 > 511)
  - /docs/blocks/2-intelligence/gateway: scrolls sideways in its box: div.b10x-table-wrap (593 > 511)
  - /docs/blocks/3-capability/knowledge: scrolls sideways in its box: div.b10x-table-wrap (521 > 511); scrolls sideways in its box: div.b10x-table-wrap (585 > 511)
  - /docs/blocks/3-capability/store: scrolls sideways in its box: div.b10x-table-wrap (513 > 511)
  - /docs/blocks/3-capability/tool: scrolls sideways in its box: div.b10x-table-wrap (606 > 511)
  - /docs/blocks/4-agent/agent: scrolls sideways in its box: div.b10x-table-wrap (540 > 511)
  - /docs/blocks/4-agent/harness: scrolls sideways in its box: div.as-life__frame (551 > 509); scrolls sideways in its box: div.b10x-table-wrap (528 > 511); scrolls sideways in its box: div.b10x-table-wrap (573 > 511); and 1 more
  - /docs/blocks/5-work/process: scrolls sideways in its box: div.b10x-table-wrap (549 > 511); scrolls sideways in its box: div.b10x-table-wrap (519 > 511)
  - /docs/blocks/5-work/work: scrolls sideways in its box: div.as-life__frame (537 > 509); scrolls sideways in its box: div.b10x-table-wrap (561 > 511); scrolls sideways in its box: div.b10x-table-wrap (598 > 511)
  - /docs/blocks/6-governance/authority: scrolls sideways in its box: div.b10x-table-wrap (573 > 511); scrolls sideways in its box: div.b10x-table-wrap (616 > 511); scrolls sideways in its box: div.b10x-table-wrap (523 > 511)
  - /docs/blocks/7-collaboration/channel: scrolls sideways in its box: div.b10x-table-wrap (558 > 511); scrolls sideways in its box: div.b10x-table-wrap (594 > 511)
  - /docs/blocks/7-collaboration/question: scrolls sideways in its box: div.b10x-table-wrap (540 > 511); scrolls sideways in its box: div.b10x-table-wrap (658 > 511); scrolls sideways in its box: div.b10x-table-wrap (519 > 511)
  - /docs/blocks/7-collaboration/trigger: scrolls sideways in its box: div.b10x-table-wrap (548 > 511); scrolls sideways in its box: div.b10x-table-wrap (573 > 511); scrolls sideways in its box: div.b10x-table-wrap (525 > 511)
  - /docs/blocks/8-place/runtime: scrolls sideways in its box: div.b10x-table-wrap (546 > 511); scrolls sideways in its box: div.b10x-table-wrap (530 > 511)
  - /docs/blocks/8-place/sandbox: scrolls sideways in its box: div.b10x-table-wrap (608 > 511)
  - /docs/blocks/8-place/workspace: scrolls sideways in its box: div.b10x-table-wrap (557 > 511)
  - /docs/blocks/9-composition/architecture: scrolls sideways in its box: div.b10x-table-wrap (532 > 511); scrolls sideways in its box: div.b10x-table-wrap (539 > 511)
  - /docs/blocks/9-composition/deployment: scrolls sideways in its box: div.b10x-table-wrap (521 > 511); scrolls sideways in its box: div.as-life__frame (1066 > 509); scrolls sideways in its box: div.as-life__frame (525 > 509); and 3 more
  - /docs/blocks/planned: scrolls sideways in its box: div.b10x-table-wrap (609 > 511); scrolls sideways in its box: div.b10x-table-wrap (548 > 511); scrolls sideways in its box: div.b10x-table-wrap (606 > 511); and 6 more
  - /docs/catalog: scrolls sideways in its box: div.as-kpis__scroll (1712 > 509)
  - /docs/catalog/author-reviewer: scrolls sideways in its box: div.b10x-table-wrap (560 > 511); scrolls sideways in its box: div.b10x-table-wrap (607 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511)
  - /docs/catalog/orchestrator-workers: scrolls sideways in its box: div.b10x-table-wrap (560 > 511); scrolls sideways in its box: div.b10x-table-wrap (607 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511)
  - /docs/catalog/scheduled-loops: scrolls sideways in its box: div.b10x-table-wrap (561 > 511); scrolls sideways in its box: div.b10x-table-wrap (598 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511)
  - /docs/catalog/scope-partition: scrolls sideways in its box: div.b10x-table-wrap (560 > 511); scrolls sideways in its box: div.b10x-table-wrap (607 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511)
  - /docs/catalog/shared-board: scrolls sideways in its box: div.b10x-table-wrap (562 > 511); scrolls sideways in its box: div.b10x-table-wrap (625 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511)
  - /docs/catalog/workstation: scrolls sideways in its box: div.b10x-table-wrap (560 > 511); scrolls sideways in its box: div.b10x-table-wrap (607 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511)
  - /docs/contract: scrolls sideways in its box: div.b10x-table-wrap (578 > 511); scrolls sideways in its box: div.b10x-table-wrap (613 > 511); scrolls sideways in its box: div.b10x-table-wrap (638 > 511)
  - /docs/fields/coding: scrolls sideways in its box: div.b10x-table-wrap (637 > 511); scrolls sideways in its box: div.b10x-table-wrap (646 > 511); scrolls sideways in its box: div.b10x-table-wrap (611 > 511); and 1 more
  - /docs/fields/coding/auto-merger: scrolls sideways in its box: div.b10x-table-wrap (607 > 511); scrolls sideways in its box: div.b10x-table-wrap (667 > 511); scrolls sideways in its box: div.b10x-table-wrap (523 > 511)
  - /docs/kpis-catalogue: scrolls sideways in its box: div.as-kpis__scroll (939 > 690)
  - /docs/ladder: page scrolls sideways: 1099 > 1024; runs past the viewport: table.ld-table (316..1099 of 1024); runs past the viewport: thead (316..1099 of 1024); and 21 more
  - /docs/packs/source-control/change: scrolls sideways in its box: div.b10x-table-wrap (570 > 511); scrolls sideways in its box: div.b10x-table-wrap (540 > 511); scrolls sideways in its box: div.b10x-table-wrap (556 > 511)
  - /docs/packs/source-control/check: scrolls sideways in its box: div.as-life__frame (522 > 509)
  - /docs/packs/source-control/repository: scrolls sideways in its box: div.b10x-table-wrap (565 > 511)
  - /docs/packs/tracking/issue: scrolls sideways in its box: div.b10x-table-wrap (536 > 511)
  - /docs/queries: scrolls sideways in its box: div.b10x-table-wrap (561 > 511)
  - /docs/scenarios: scrolls sideways in its box: div.b10x-table-wrap (526 > 511); scrolls sideways in its box: div.b10x-table-wrap (920 > 511)
  - /docs/studio: scrolls sideways in its box: div.b10x-table-wrap (549 > 511); scrolls sideways in its box: div.b10x-table-wrap (554 > 511); scrolls sideways in its box: div.b10x-table-wrap (578 > 511)
- 768x1024 (measured): 5 page(s)
  - /docs/blocks/9-composition/deployment: scrolls sideways in its box: div.as-life__frame (1066 > 734)
  - /docs/catalog: scrolls sideways in its box: div.as-kpis__scroll (1712 > 734)
  - /docs/kpis-catalogue: scrolls sideways in its box: div.as-kpis__scroll (939 > 734)
  - /docs/ladder: page scrolls sideways: 799 > 768; runs past the viewport: table.ld-table (16..799 of 768); runs past the viewport: thead (16..799 of 768); and 21 more
  - /docs/scenarios: scrolls sideways in its box: div.b10x-table-wrap (920 > 736)
- 390x844 (measured): 70 page(s)
  - /docs/architectures: scrolls sideways in its box: div.b10x-table-wrap (716 > 358); scrolls sideways in its box: div.b10x-table-wrap (366 > 358); scrolls sideways in its box: div.b10x-table-wrap (397 > 358); and 1 more
  - /docs/architectures/author-reviewer: scrolls sideways in its box: div.b10x-table-wrap (489 > 358); scrolls sideways in its box: div.b10x-table-wrap (605 > 358); scrolls sideways in its box: div.b10x-table-wrap (607 > 358); and 3 more
  - /docs/architectures/console: scrolls sideways in its box: div.b10x-table-wrap (598 > 358); scrolls sideways in its box: div.b10x-table-wrap (667 > 358)
  - /docs/architectures/handoff: scrolls sideways in its box: div.b10x-table-wrap (598 > 358); scrolls sideways in its box: div.b10x-table-wrap (667 > 358)
  - /docs/architectures/orchestrator-workers: scrolls sideways in its box: div.b10x-table-wrap (529 > 358); scrolls sideways in its box: div.b10x-table-wrap (598 > 358); scrolls sideways in its box: div.b10x-table-wrap (607 > 358); and 3 more
  - /docs/architectures/parallel-unaware: scrolls sideways in its box: div.b10x-table-wrap (598 > 358); scrolls sideways in its box: div.b10x-table-wrap (667 > 358)
  - /docs/architectures/planner-executor: scrolls sideways in its box: div.b10x-table-wrap (625 > 358); scrolls sideways in its box: div.b10x-table-wrap (667 > 358); scrolls sideways in its box: div.b10x-table-wrap (388 > 358)
  - /docs/architectures/scheduled-loops: scrolls sideways in its box: div.b10x-table-wrap (450 > 358); scrolls sideways in its box: div.b10x-table-wrap (600 > 358); scrolls sideways in its box: div.b10x-table-wrap (598 > 358); and 3 more
  - /docs/architectures/scope-partition: scrolls sideways in its box: div.b10x-table-wrap (424 > 358); scrolls sideways in its box: div.b10x-table-wrap (599 > 358); scrolls sideways in its box: div.b10x-table-wrap (607 > 358); and 3 more
  - /docs/architectures/shared-board: scrolls sideways in its box: div.b10x-table-wrap (430 > 358); scrolls sideways in its box: div.b10x-table-wrap (641 > 358); scrolls sideways in its box: div.b10x-table-wrap (625 > 358); and 3 more
  - /docs/architectures/solo: scrolls sideways in its box: div.b10x-table-wrap (598 > 358); scrolls sideways in its box: div.b10x-table-wrap (667 > 358)
  - /docs/architectures/team-with-console: scrolls sideways in its box: div.b10x-table-wrap (598 > 358); scrolls sideways in its box: div.b10x-table-wrap (667 > 358); scrolls sideways in its box: div.b10x-table-wrap (384 > 358)
  - /docs/architectures/workstation: scrolls sideways in its box: div.b10x-table-wrap (530 > 358); scrolls sideways in its box: div.b10x-table-wrap (607 > 358); scrolls sideways in its box: div.b10x-table-wrap (667 > 358); and 3 more
  - /docs/architectures/workstation-ingress: scrolls sideways in its box: div.b10x-table-wrap (607 > 358); scrolls sideways in its box: div.b10x-table-wrap (667 > 358)
  - /docs/blocks: scrolls sideways in its box: div.as-map__frame (780 > 356); scrolls sideways in its box: div.b10x-table-wrap (472 > 358)
  - /docs/blocks/0-foundation/shared: scrolls sideways in its box: div.b10x-table-wrap (378 > 358)
  - /docs/blocks/1-principals/delegation: scrolls sideways in its box: div.b10x-table-wrap (484 > 358); scrolls sideways in its box: div.b10x-table-wrap (391 > 358); scrolls sideways in its box: div.b10x-table-wrap (376 > 358); and 9 more
  - /docs/blocks/1-principals/principal: scrolls sideways in its box: div.b10x-table-wrap (362 > 358); scrolls sideways in its box: div.b10x-table-wrap (388 > 358); scrolls sideways in its box: div.b10x-table-wrap (626 > 358); and 3 more
  - /docs/blocks/10-evaluation/experiment: scrolls sideways in its box: div.as-life__frame (470 > 356); scrolls sideways in its box: div.b10x-table-wrap (391 > 358); scrolls sideways in its box: div.b10x-table-wrap (398 > 358); and 7 more
  - /docs/blocks/10-evaluation/kpi: scrolls sideways in its box: div.b10x-table-wrap (415 > 358); scrolls sideways in its box: div.b10x-table-wrap (454 > 358); scrolls sideways in its box: div.b10x-table-wrap (502 > 358); and 5 more
  - /docs/blocks/2-intelligence/gateway: scrolls sideways in its box: div.b10x-table-wrap (387 > 358); scrolls sideways in its box: div.as-life__frame (373 > 356); scrolls sideways in its box: div.b10x-table-wrap (382 > 358); and 5 more
  - /docs/blocks/2-intelligence/model: scrolls sideways in its box: div.b10x-table-wrap (372 > 358); scrolls sideways in its box: div.b10x-table-wrap (417 > 358); scrolls sideways in its box: div.b10x-table-wrap (360 > 358); and 3 more
  - /docs/blocks/3-capability/knowledge: scrolls sideways in its box: div.b10x-table-wrap (375 > 358); scrolls sideways in its box: div.b10x-table-wrap (412 > 358); scrolls sideways in its box: div.b10x-table-wrap (387 > 358); and 6 more
  - /docs/blocks/3-capability/store: scrolls sideways in its box: div.b10x-table-wrap (363 > 358); scrolls sideways in its box: div.b10x-table-wrap (372 > 358); scrolls sideways in its box: div.as-life__frame (500 > 356); and 8 more
  - /docs/blocks/3-capability/tool: scrolls sideways in its box: div.b10x-table-wrap (413 > 358); scrolls sideways in its box: div.b10x-table-wrap (375 > 358); scrolls sideways in its box: div.b10x-table-wrap (441 > 358); and 4 more
  - /docs/blocks/4-agent/agent: scrolls sideways in its box: div.b10x-table-wrap (362 > 358); scrolls sideways in its box: div.b10x-table-wrap (380 > 358); scrolls sideways in its box: div.b10x-table-wrap (369 > 358); and 8 more
  - /docs/blocks/4-agent/harness: scrolls sideways in its box: div.b10x-table-wrap (367 > 358); scrolls sideways in its box: div.b10x-table-wrap (368 > 358); scrolls sideways in its box: div.b10x-table-wrap (512 > 358); and 25 more
  - /docs/blocks/5-work/process: scrolls sideways in its box: div.b10x-table-wrap (361 > 358); scrolls sideways in its box: div.b10x-table-wrap (549 > 358); scrolls sideways in its box: div.b10x-table-wrap (501 > 358); and 1 more
  - /docs/blocks/5-work/work: scrolls sideways in its box: div.as-life__frame (537 > 356); scrolls sideways in its box: div.b10x-table-wrap (413 > 358); scrolls sideways in its box: div.b10x-table-wrap (449 > 358); and 19 more
  - /docs/blocks/6-governance/authority: scrolls sideways in its box: div.b10x-table-wrap (483 > 358); scrolls sideways in its box: div.b10x-table-wrap (420 > 358); scrolls sideways in its box: div.b10x-table-wrap (378 > 358); and 13 more
  - /docs/blocks/7-collaboration/channel: scrolls sideways in its box: div.b10x-table-wrap (376 > 358); scrolls sideways in its box: div.b10x-table-wrap (416 > 358); scrolls sideways in its box: div.as-life__frame (446 > 356); and 19 more
  - /docs/blocks/7-collaboration/question: scrolls sideways in its box: div.b10x-table-wrap (428 > 358); scrolls sideways in its box: div.as-life__frame (382 > 356); scrolls sideways in its box: div.b10x-table-wrap (372 > 358); and 6 more
  - /docs/blocks/7-collaboration/trigger: scrolls sideways in its box: div.b10x-table-wrap (474 > 358); scrolls sideways in its box: div.as-life__frame (449 > 356); scrolls sideways in its box: div.as-life__frame (507 > 356); and 16 more
  - /docs/blocks/8-place/resource: scrolls sideways in its box: div.b10x-table-wrap (368 > 358); scrolls sideways in its box: div.as-life__frame (486 > 356); scrolls sideways in its box: div.b10x-table-wrap (384 > 358); and 3 more
  - /docs/blocks/8-place/runtime: scrolls sideways in its box: div.b10x-table-wrap (387 > 358); scrolls sideways in its box: div.b10x-table-wrap (361 > 358); scrolls sideways in its box: div.b10x-table-wrap (459 > 358); and 3 more
  - /docs/blocks/8-place/sandbox: scrolls sideways in its box: div.b10x-table-wrap (608 > 358); scrolls sideways in its box: div.b10x-table-wrap (482 > 358); scrolls sideways in its box: div.b10x-table-wrap (467 > 358)
  - /docs/blocks/8-place/workspace: scrolls sideways in its box: div.b10x-table-wrap (376 > 358); scrolls sideways in its box: div.as-life__frame (464 > 356); scrolls sideways in its box: div.b10x-table-wrap (385 > 358); and 8 more
  - /docs/blocks/9-composition/architecture: scrolls sideways in its box: div.b10x-table-wrap (394 > 358); scrolls sideways in its box: div.b10x-table-wrap (434 > 358); scrolls sideways in its box: div.b10x-table-wrap (470 > 358); and 23 more
  - /docs/blocks/9-composition/deployment: scrolls sideways in its box: div.b10x-table-wrap (506 > 358); scrolls sideways in its box: div.as-life__frame (493 > 356); scrolls sideways in its box: div.b10x-table-wrap (521 > 358); and 22 more
  - /docs/blocks/planned: scrolls sideways in its box: div.b10x-table-wrap (609 > 358); scrolls sideways in its box: div.b10x-table-wrap (548 > 358); scrolls sideways in its box: div.b10x-table-wrap (606 > 358); and 6 more
  - /docs/catalog: scrolls sideways in its box: div.as-kpis__scroll (1712 > 356)
  - /docs/catalog/author-reviewer: scrolls sideways in its box: div.b10x-table-wrap (431 > 358); scrolls sideways in its box: div.b10x-table-wrap (560 > 358); scrolls sideways in its box: div.b10x-table-wrap (463 > 358); and 2 more
  - /docs/catalog/orchestrator-workers: scrolls sideways in its box: div.b10x-table-wrap (410 > 358); scrolls sideways in its box: div.b10x-table-wrap (560 > 358); scrolls sideways in its box: div.b10x-table-wrap (463 > 358); and 2 more
  - /docs/catalog/scheduled-loops: scrolls sideways in its box: div.b10x-table-wrap (419 > 358); scrolls sideways in its box: div.b10x-table-wrap (561 > 358); scrolls sideways in its box: div.b10x-table-wrap (463 > 358); and 2 more
  - /docs/catalog/scope-partition: scrolls sideways in its box: div.b10x-table-wrap (383 > 358); scrolls sideways in its box: div.b10x-table-wrap (560 > 358); scrolls sideways in its box: div.b10x-table-wrap (463 > 358); and 2 more
  - /docs/catalog/shared-board: scrolls sideways in its box: div.b10x-table-wrap (562 > 358); scrolls sideways in its box: div.b10x-table-wrap (463 > 358); scrolls sideways in its box: div.b10x-table-wrap (625 > 358); and 1 more
  - /docs/catalog/workstation: scrolls sideways in its box: div.b10x-table-wrap (473 > 358); scrolls sideways in its box: div.b10x-table-wrap (560 > 358); scrolls sideways in its box: div.b10x-table-wrap (463 > 358); and 2 more
  - /docs/contract: scrolls sideways in its box: div.b10x-table-wrap (480 > 326); scrolls sideways in its box: div.b10x-table-wrap (374 > 358); scrolls sideways in its box: div.b10x-table-wrap (578 > 358); and 3 more
  - /docs/dashboard: scrolls sideways in its box: div.b10x-table-wrap (381 > 358)
  - /docs/deployment: scrolls sideways in its box: div.b10x-table-wrap (407 > 358); scrolls sideways in its box: div.b10x-table-wrap (448 > 358); scrolls sideways in its box: div.b10x-table-wrap (414 > 358); and 1 more
  - /docs/fields: scrolls sideways in its box: div.b10x-table-wrap (422 > 358)
  - /docs/fields/coding: scrolls sideways in its box: div.b10x-table-wrap (637 > 358); scrolls sideways in its box: div.b10x-table-wrap (646 > 358); scrolls sideways in its box: div.b10x-table-wrap (611 > 358); and 2 more
  - /docs/fields/coding/auto-merger: scrolls sideways in its box: div.b10x-table-wrap (607 > 358); scrolls sideways in its box: div.b10x-table-wrap (667 > 358); scrolls sideways in its box: div.b10x-table-wrap (523 > 358)
  - /docs/getting-started: scrolls sideways in its box: div.b10x-table-wrap (453 > 358); scrolls sideways in its box: div.b10x-table-wrap (368 > 358)
  - /docs/kpis: scrolls sideways in its box: div.b10x-table-wrap (409 > 358)
  - /docs/kpis-catalogue: scrolls sideways in its box: div.as-kpis__scroll (939 > 356)
  - /docs/ladder: page scrolls sideways: 799 > 390; runs past the viewport: table.ld-table (16..502 of 390); runs past the viewport: thead (16..502 of 390); and 96 more
  - /docs/packs: scrolls sideways in its box: div.b10x-table-wrap (483 > 358); scrolls sideways in its box: div.b10x-table-wrap (566 > 358); scrolls sideways in its box: div.b10x-table-wrap (512 > 358); and 1 more
  - /docs/packs/files/toolset: scrolls sideways in its box: div.b10x-table-wrap (440 > 358); scrolls sideways in its box: div.b10x-table-wrap (431 > 358); scrolls sideways in its box: div.b10x-table-wrap (384 > 358); and 7 more
  - /docs/packs/shell/toolset: scrolls sideways in its box: div.b10x-table-wrap (421 > 358); scrolls sideways in its box: div.b10x-table-wrap (366 > 358); scrolls sideways in its box: div.b10x-table-wrap (483 > 358); and 7 more
  - /docs/packs/source-control/change: scrolls sideways in its box: div.b10x-table-wrap (418 > 358); scrolls sideways in its box: div.b10x-table-wrap (570 > 358); scrolls sideways in its box: div.b10x-table-wrap (495 > 358); and 11 more
  - /docs/packs/source-control/check: scrolls sideways in its box: div.b10x-table-wrap (370 > 358); scrolls sideways in its box: div.as-life__frame (522 > 356); scrolls sideways in its box: div.b10x-table-wrap (380 > 358); and 3 more
  - /docs/packs/source-control/forge: scrolls sideways in its box: div.b10x-table-wrap (410 > 358); scrolls sideways in its box: div.b10x-table-wrap (381 > 358); scrolls sideways in its box: div.b10x-table-wrap (362 > 358); and 6 more
  - /docs/packs/source-control/repository: scrolls sideways in its box: div.b10x-table-wrap (420 > 358); scrolls sideways in its box: div.b10x-table-wrap (385 > 358); scrolls sideways in its box: div.b10x-table-wrap (386 > 358); and 10 more
  - /docs/packs/tracking/board: scrolls sideways in its box: div.b10x-table-wrap (381 > 358); scrolls sideways in its box: div.b10x-table-wrap (475 > 358); scrolls sideways in its box: div.b10x-table-wrap (431 > 358)
  - /docs/packs/tracking/issue: scrolls sideways in its box: div.b10x-table-wrap (450 > 358); scrolls sideways in its box: div.b10x-table-wrap (440 > 358); scrolls sideways in its box: div.b10x-table-wrap (536 > 358); and 2 more
  - /docs/packs/tracking/queue: scrolls sideways in its box: div.as-life__frame (469 > 356); scrolls sideways in its box: div.b10x-table-wrap (362 > 358); scrolls sideways in its box: div.b10x-table-wrap (475 > 358); and 1 more
  - /docs/queries: scrolls sideways in its box: div.b10x-table-wrap (561 > 358)
  - /docs/scenarios: scrolls sideways in its box: div.b10x-table-wrap (390 > 358); scrolls sideways in its box: div.b10x-table-wrap (526 > 358); scrolls sideways in its box: div.b10x-table-wrap (365 > 358); and 5 more
  - /docs/studio: scrolls sideways in its box: div.b10x-table-wrap (384 > 358); scrolls sideways in its box: div.b10x-table-wrap (549 > 358); scrolls sideways in its box: div.b10x-table-wrap (554 > 358); and 1 more

### Embedded architecture frames

none

### Console errors

none

## Metrics, light theme (lower is better)

A run that stopped before its target has no metrics here and in no sum (S-02, T5).

| task | screen_only.actions | screen_only.looks | screen_only.steers | screen_only.time_to_act_steps.max | glance_cost.median | glance_cost.p95 | reading_load.max | reading_load.median | layout_shift.score |
|---|---|---|---|---|---|---|---|---|---|
| best-variant-of-author-reviewer@1440x900 | 4 (base 4) | 5 (base 5) | 0 (base 0) | 2 (base 2) | 1 (base 1) | 3 (base 3) | 326 (base 326) (S-02 318) | 249 (base 249) (S-02 240) | 0 (base 0) |
| best-variant-of-author-reviewer@1280x800 | 4 (base 4) | 5 (base 5) | 0 (base 0) | 2 (base 2) | 1 (base 1) | 3 (base 3) | 268 (base 268) (S-02 269) | 215 (base 215) (S-02 210) | 0 (base 0) |
| find-harness-kpis@1440x900 | 6 (base 6) (S-02 5) | 7 (base 7) (S-02 6) | 0 (base 0) | 3 (base 3) | 1 (base 1) | 3 (base 3) | 441 (base 438) (S-02 417) | 322 (base 322) (S-02 350.5) | 0 (base 0) |
| find-harness-kpis@1280x800 | 6 (base 6) (S-02 5) | 7 (base 7) (S-02 6) | 0 (base 0) | 3 (base 3) | 1 (base 1) | 3 (base 3) | 456 (base 453) (S-02 435) | 302 (base 302) (S-02 273.5) | 0 (base 0) |
| gate-kpis-of-authority@1440x900 | 4 (base 4) | 4 (base 4) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 2 (base 2) | 306 (base 306) (S-02 307) | 257 (base 257) (S-02 258) | 0 (base 0) |
| gate-kpis-of-authority@1280x800 | 4 (base 4) | 4 (base 4) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 3 (base 3) | 219 (base 219) (S-02 223) | 211 (base 211) (S-02 215) | 0 (base 0) |
| layer-of-workspace@1440x900 | 2 (base 2) | 3 (base 3) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 2 (base 2) | 427 (base 424) (S-02 403) | 391 (base 388) (S-02 367) | 0 (base 0) |
| layer-of-workspace@1280x800 | 2 (base 2) | 3 (base 3) | 0 (base 0) | 1 (base 1) | 1 (base 1) | 3 (base 3) | 418 (base 415) (S-02 397) | 296 (base 296) (S-02 278) | 0 (base 0) |
| price-type-of-model@1440x900 | 8 (base 8) | 9 (base 9) | 0 (base 0) | 4 (base 4) | 3 (base 3) | 3 (base 3) | 441 (base 441) | 202 (base 202) | 0 (base 0) |
| price-type-of-model@1280x800 | 9 (base 9) | 10 (base 10) | 0 (base 0) | 5 (base 5) | 3 (base 3) | 3 (base 3) | 456 (base 456) | 179 (base 179) | 0 (base 0) |
| toolcall-lifecycle@1440x900 | 6 (base 6) | 7 (base 7) | 0 (base 0) | 3 (base 3) | 1 (base 1) | 3 (base 3) | 441 (base 438) (S-02 417) | 320 (base 320) (S-02 293) | 0 (base 0) |
| toolcall-lifecycle@1280x800 | 6 (base 6) | 7 (base 7) | 0 (base 0) | 3 (base 3) | 1 (base 1) | 3 (base 3) | 456 (base 453) (S-02 435) | 296 (base 296) (S-02 253) | 0 (base 0) |
| trigger-block-lifecycle@1440x900 | 5 (base 5) | 6 (base 6) | 0 (base 0) | 2 (base 2) | 1 (base 1) | 3 (base 3) | 465 (base 462) (S-02 441) | 224.5 (base 224.5) (S-02 203.5) | 0 (base 0) |
| trigger-block-lifecycle@1280x800 | 6 (base 6) | 7 (base 7) | 0 (base 0) | 2 (base 2) | 1 (base 1) | 3 (base 3) | 454 (base 451) (S-02 433) | 197 (base 192) (S-02 171) | 0 (base 0) |
| what-question-depends-on@1440x900 | 4 (base 4) | 5 (base 5) | 0 (base 0) | 2 (base 2) | 1 (base 1) | 3 (base 3) | 465 (base 462) (S-02 441) | 210 (base 209) (S-02 188) | 0 (base 0) |
| what-question-depends-on@1280x800 | 4 (base 4) | 5 (base 5) | 0 (base 0) | 2 (base 2) | 1 (base 1) | 3 (base 3) | 454 (base 451) (S-02 433) | 192 (base 191) (S-02 175) | 0 (base 0) |

## Worst moments

- find-harness-kpis 390x844 dark, after the link ^harness\b in the main on /docs/blocks/4-agent/harness: 19 problem(s) (measured only). ![](shots/find-harness-kpis-390x844-dark-11.jpg)
- toolcall-lifecycle 390x844 dark, after the link ^harness\b in the main on /docs/blocks/4-agent/harness: 19 problem(s) (measured only). ![](shots/toolcall-lifecycle-390x844-dark-11.jpg)
- best-variant-of-author-reviewer 390x844 dark, completion on /docs/architectures/author-reviewer: 6 problem(s), the run does not complete (measured only). ![](shots/best-variant-of-author-reviewer-390x844-dark-09.jpg)
- trigger-block-lifecycle 390x844 dark, after the link ^trigger\b in the main on /docs/blocks/7-collaboration/trigger: 16 problem(s) (measured only). ![](shots/trigger-block-lifecycle-390x844-dark-10.jpg)
- layer-of-workspace 390x844 dark, completion on /docs/blocks: 2 problem(s), the run does not complete (measured only). ![](shots/layer-of-workspace-390x844-dark-04.jpg)
- gate-kpis-of-authority 1024x768 dark, completion on /docs/kpis-catalogue: 1 problem(s), the run does not complete (measured only). ![](shots/gate-kpis-of-authority-1024x768-dark-15.jpg)
- gate-kpis-of-authority 768x1024 dark, completion on /docs/kpis-catalogue: 1 problem(s), the run does not complete (measured only). ![](shots/gate-kpis-of-authority-768x1024-dark-04.jpg)
- gate-kpis-of-authority 390x844 dark, completion on /docs/kpis-catalogue: 1 problem(s), the run does not complete (measured only). ![](shots/gate-kpis-of-authority-390x844-dark-07.jpg)

## Completion frames

- best-variant-of-author-reviewer 1440x900 dark: ![](shots/best-variant-of-author-reviewer-1440x900-dark-05.jpg)
- best-variant-of-author-reviewer 1440x900 light: ![](shots/best-variant-of-author-reviewer-1440x900-light-05.jpg)
- find-harness-kpis 1440x900 dark: ![](shots/find-harness-kpis-1440x900-dark-07.jpg)
- find-harness-kpis 1440x900 light: ![](shots/find-harness-kpis-1440x900-light-07.jpg)
- gate-kpis-of-authority 1440x900 dark: ![](shots/gate-kpis-of-authority-1440x900-dark-04.jpg)
- gate-kpis-of-authority 1440x900 light: ![](shots/gate-kpis-of-authority-1440x900-light-04.jpg)
- layer-of-workspace 1440x900 dark: ![](shots/layer-of-workspace-1440x900-dark-03.jpg)
- layer-of-workspace 1440x900 light: ![](shots/layer-of-workspace-1440x900-light-03.jpg)
- price-type-of-model 1440x900 dark: ![](shots/price-type-of-model-1440x900-dark-09.jpg)
- price-type-of-model 1440x900 light: ![](shots/price-type-of-model-1440x900-light-09.jpg)
- toolcall-lifecycle 1440x900 dark: ![](shots/toolcall-lifecycle-1440x900-dark-07.jpg)
- toolcall-lifecycle 1440x900 light: ![](shots/toolcall-lifecycle-1440x900-light-07.jpg)
- trigger-block-lifecycle 1440x900 dark: ![](shots/trigger-block-lifecycle-1440x900-dark-06.jpg)
- trigger-block-lifecycle 1440x900 light: ![](shots/trigger-block-lifecycle-1440x900-light-06.jpg)
- what-question-depends-on 1440x900 dark: ![](shots/what-question-depends-on-1440x900-dark-05.jpg)
- what-question-depends-on 1440x900 light: ![](shots/what-question-depends-on-1440x900-light-05.jpg)

Contact sheets: ![light](shots/contact-light.jpg) ![dark](shots/contact-dark.jpg)

## Findings

As of this report; the review agents file theirs after it.

- SUF-001 S2 closed: The embedded architecture frame shows the site's landing page, not the architecture, when the site is served by docusaurus serve
- SUF-002 S2 closed: On an architecture page the best variant is 6 to 7 scrolls down, under a 2052 px frame, with no on-page contents to jump there
- SUF-003 S3 open: The layer map is taller than a screen, so most block cards are below the fold when the map opens
- SUF-004 S3 open: The filter chips of the KPI catalogue have names that fuse the label and the count, "gate34", "no gate80", "correctness42"
- SUF-005 S3 closed: By keyboard, a block page's contents list comes after every link of the article: 87 key presses to reach the KPIs of harness, with the skip link
- SUF-006 S3 open: The KPI catalogue table scrolls sideways in its box below the gating widths; at 390x844 a filtered row is never fully in view
- SUF-007 S3 open: Tables and lifecycle diagrams scroll sideways in their box at 1024x768 (15 pages) and on a phone (29 of 39 pages)
- SUF-008 S2 closed: A lifecycle diagram that scrolls sideways on a phone cannot be reached by keyboard (axe-core serious, scrollable-region-focusable)
- SUF-009 S3 open: On a phone the layer map is 780 px wide in a 356 px box, so a block card and its layer label are not on the screen together
- SUF-010 S3 closed: At 768x1024 the open menu draws its 637 px panel in a 352 px drawer, so its links run under the drawer's edge
- SUF-011 S3 closed: In the open menu at 768x1024 the site title is cut off with an ellipsis and no way to read it whole
- SUF-012 S3 open: The KPI catalogue is only the last entry of the sidebar, below the fold, and the navbar's "KPIs" opens a different page that does not link to it
- SUF-013 S3 closed: Key data of the KPI tables and the block map is below 14 px: the gate marker is 9.7 px, the column heads 10.9 px, the cell text 13.4 px
- SUF-014 S3 open: The cards of the layer map cut their description with an ellipsis and give it whole only in a hover tooltip, and their counts read "ent", "cmd", "evt"
- SUF-015 S2 open: Type names in the tables of block pages break mid-word at every width, the gating ones included: "option / al / timesta / mp", "HarnessSess / ionId"
- SUF-016 S3 closed: The Building blocks page gives three counts in its first screen: "21 blocks" in the header, "24 blocks" in the text below, and "1 of 13" in the kicker
- SUF-017 S3 closed: A lifecycle diagram marks its end states only by a double border; the words "ends in ..." are in the aria-label alone
- SUF-018 S3 closed: A type link lands its row just under the navbar, but the row is not marked as the target: no :target style, the anchor is an empty span
- SUF-019 S3 open: The agentic ladder page scrolls sideways as a whole page at 1024x768, 768x1024 and 390x844: its reference tables run past the viewport
- SUF-020 S3 open: Three pages scroll a box sideways at both gating viewports: the deployment lifecycle, the catalog table and the scenarios table
