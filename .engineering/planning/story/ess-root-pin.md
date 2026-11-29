---
format: aep.planning-md/3
id: story:ess-root-pin
kind: story
status: implemented
title: The root ESS pin moves to 0.99.2 beside the blocks pin
relations:
- decomposes: epic:building-blocks
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T05:11:58Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T05:11:58Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T05:11:58Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Every `ess` call of the local gate runs the release CI runs. `~/.cargo/bin/ess` on the build host is
now 0.99.14; `blocks/ess-inputs.yaml` pins `ess 0.99.2`, but the root `ess-inputs.yaml` says only
`requires: ess 0.99`, so `spec/`, `studio/` and the packs checks ran 0.99.14 locally against 0.99.2
in CI (`.github/workflows/pages.yml` `ESS_VERSION: "0.99.2"`, `release.yml`).

## Scope

- Root `ess-inputs.yaml`: `requires: ess 0.99.2`; any other `ess-inputs.yaml` with a range pin
  (`git grep -n 'requires: ess' -- '*ess-inputs.yaml'`).
- A check in the gate (a script under `scripts/` or a test) that every `requires: ess` in the
  repository names the exact version CI installs (`ESS_VERSION` of the workflows), so the two
  cannot drift; it fails on a range pin and on a pin that differs from CI.
- AGENTS.md: the ESS section names the one pinned release and the check.

## Acceptance

- Failing first: the check, red on main (the root pin is a range).
- `ess specify toolchain which` at the repository root names 0.99.2.
- `slot task check` green (run without `ESS_TOOLCHAIN`).

## Not in scope

Moving the pin to a newer release (the ESS pin move waits for a release with the MarkLost fix and
no slower blocks synthesis).

## Delivered

In batch 10 (integration/2026-11-29-d, PR #53, merge 7e9c076). 
