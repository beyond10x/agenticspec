---
format: aep.planning-md/3
id: story:ess-pin-current
kind: story
status: implemented
title: agenticspec runs ESS 0.99.17 everywhere
relations:
- decomposes: epic:building-blocks
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T07:08:43Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T07:08:43Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T07:08:43Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

agenticspec runs the current ESS release everywhere: the local gate, CI and the docs build all use
one pinned version, the newest release at the start of this story (0.99.17; take 0.99.18 if it is
released when you start: `gh release list -R beyond10x/ess -L 3` or `ess specify toolchain install`).

## Scope

- Every `requires: ess` pin (`blocks/ess-inputs.yaml`, the root `ess-inputs.yaml`, any other) and
  every workflow `ESS_VERSION` move together; the drift check added in batch 10 stays green.
- Run `ess specify validate` on every specification with the new release first and fix what it
  refuses, as its hints say (blocks, spec/, studio/, packs).
- Regenerate committed suites and generated output (`task generate`, the blocks suite, bundles,
  ports, contracts, docs) and read the suite change with `ess verify conform diff`.
- The system suite's 15 known synthesis defects (`ess-known-failures` or the known list the gate
  uses): rerun them; drop every one the new release fixes; name any new failure.
- The three ESS limits in `design/ess-repro/` (synth-list-names-other-row,
  guard-through-two-relations, missing-row-before-state): run each repro on the new release and
  say which still reproduces. Where one is fixed, close its gap in the block in this story only if
  it is the harness tools-list guard (`blocks/4-agent/harness.yaml`, RequestToolCall refuses a tool
  the revision's tools list does not name); otherwise report it.
- AGENTS.md: the ESS section names the new release.

## Acceptance

- Blocks synthesis time measured before (0.99.2) and after (new release) with the same command,
  twice each; a slowdown over 20 % is reported with both numbers and is not landed without saying so.
- `ess specify toolchain which` at the root names the new release.
- `slot --timeout 30m task check` green without ESS_TOOLCHAIN set.

## Not in scope

Other block changes.

## Notes from the ess session (2026-11-29)

- 0.99.17 synthesizes again the 7 MarkLost scenarios lost since 0.99.4; a guard comparing a created identity with a literal is refused as ESS-SYNTH-026 instead of a failing scenario.
- 0.99.18 (in release) cuts blocks synthesis from 87-91 s to 61-62 s and memory from 7.7-8.8 GB to 3.8 GB, suites byte-identical. Prefer 0.99.18 if it is out when you reach the pin; otherwise land 0.99.17.

## Delivered

In batch 11 (integration/2026-11-29-e, PR #55, merge 374222d). 0.99.18 (synthesis fix) is not released yet; the pin moves again when it is. The three design/ess-repro limits still reproduce.
