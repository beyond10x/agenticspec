---
format: aep.planning-md/3
id: story:ess-pin-and-synthesis-time
kind: story
status: implemented
title: Move the ess pin to 0.99.26 and measure block synthesis against the step budget
scope:
- confidence: cited
  path: .github/workflows/pages.yml
- confidence: cited
  path: .github/workflows/release.yml
- confidence: cited
  path: AGENTS.md
- confidence: cited
  path: CHANGELOG.md
- confidence: inferred
  path: architectures/projections/workstation-ingress
- confidence: cited
  path: blocks/7-collaboration/channel.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: cited
  path: blocks/known-synthesis-refusals.txt
- confidence: cited
  path: blocks/ports.json
- confidence: cited
  path: blocks/scenarios/channel/message-lifecycle.yaml
- confidence: cited
  path: bundles
- confidence: inferred
  path: crates/agenticspec-cli-contract
- confidence: cited
  path: crates/agenticspec-views/tests/fixtures/mini/blocks/ess-inputs.yaml
- confidence: cited
  path: crates/agenticstudio/src/generated/architecture
- confidence: cited
  path: crates/agenticstudio/src/generated/session
- confidence: cited
  path: crates/agenticstudio/src/generated/studio
- confidence: cited
  path: design/ess-repro
- confidence: cited
  path: ess-inputs.yaml
- confidence: inferred
  path: generated
- confidence: cited
  path: packs/known-synthesis-defects.txt
- confidence: cited
  path: scripts/fixtures
- confidence: cited
  path: studio/ess-inputs.yaml
- confidence: cited
  path: ui/app/src/generated
- confidence: cited
  path: ui/views/blocks.sources.sha256
- confidence: cited
  path: ui/views/examples
- confidence: cited
  path: ui/views/examples/ports.json
- confidence: cited
  path: website/static/architectures
- confidence: cited
  path: website/static/catalog
- confidence: cited
  path: website/static/fields/coding/auto-merger.contract.yaml
revision: 13
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T21:04:19Z", actor: "human:operator", revision: 11}
- {from: "proposed", to: "active", at: "2026-11-30T21:04:19Z", actor: "human:operator", revision: 12}
- {from: "active", to: "implemented", at: "2026-12-01T15:47:07Z", actor: "human:operator", revision: 13, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

Synthesizing the block suite after a change to `blocks/` runs far over the step budget (AGENTS.md
§ Tests stay fast: a step within 120 s). Measured in batch r on ess 0.99.22, one pool job each:

- R150: 498 s inside `check:blocks` and 497 s inside `check:fields` on the remote build node; 946 s
  for a synthesis of the base on the workstation.
- R151: 462 s on the base, 506 s and 525 s with the change.
- R152: `check:blocks` and `check:fields` each spent about 11 minutes rebuilding their cached suite.
- R148: a synthesis of the base hit a 15-minute limit before printing a count.
- R140: 534 s (`check:blocks`) and 546 s (`check:fields`) of synthesis on the workstation.
- CI: the `gate` job of `.github/workflows/pages.yml` (`timeout-minutes: 30`) takes about 30
  minutes on a change to `blocks/`; the first run of pull request #78 was cut at the limit while
  it saved its cache.

The test step reads the cached suite and stays within budget (41-48 s); the cost is paid by every
change to `blocks/`, once per gate.

Synthesis on 0.99.22 also drops scenarios. R140's guard `not-the-delegate` (`when_related` via
`input.delegation_id`, `delegate != input.sender_principal`,
`blocks/7-collaboration/channel.yaml:1330-1339`) left no sent message for the commands that read
one: every `MarkDelivered`, `MarkRead`, `MarkReadInTurn` and `MarkLost` scenario was refused
(ESS-SYNTH-004), and the block suite went from 1286 to 1270 scenarios on R140's change. The
authored scenario `blocks/scenarios/channel/message-lifecycle.yaml` walks those paths by hand and
covers 19 of the lost checks.

The releases after the pin:

- 0.99.23: synthesis of a command with several row-set refusals no longer grows with each one.
- 0.99.26: synthesis writes the scenarios a `when_related` guard comparing a related row's field
  with an `Optional` input cost (its CHANGELOG names `delegate != input.poster`, R140's shape). It
  is the first release with that fix, so it is the target. It was in its release gate when this
  revision was written; this story starts when it is published.

## Outcome

Every `requires: ess` of the repository names 0.99.26, and CI installs it. The synthesis time of
`check:blocks` and `check:fields` on a cold cache is measured before and after the move, one pool
job each, and written in this story; so is the wall time of the CI `gate` job. Where synthesis is
still over 120 s, an issue on the ess repository names the commands that cost most and the time,
and this story stays open on it. The block suite counts its scenarios again: the ones R140's guard
cost are synthesized.

The specification format stays `ess/37`; the raise to `ess/39` is
`story:caller-checks-in-related-guards`, which depends on this story.

### Moving the pin

- `ess specify toolchain install 0.99.26 --pin` at the root: it downloads and verifies the
  release and writes `requires: ess 0.99.26` into the nearest `ess-inputs.yaml` only. The other
  27 files with a `requires: ess` line move by hand in the same change (`blocks/`, `studio/`,
  `crates/agenticspec-views/tests/fixtures/mini/blocks/`, 16 under `design/ess-repro/`, 8 under
  `scripts/fixtures/`).
- `.github/workflows/pages.yml` and `release.yml`: `ESS_VERSION` 0.99.26, `ESS_SHA256` of
  `ess-0.99.26-x86_64-unknown-linux-gnu.tar.gz` from the release's `SHA256SUMS`, and the cache keys
  `blocks-conform-ess-…` and `system-conform-ess-…` (`pages.yml:210`, `:216`). The `Install ess`
  steps check `ess --version` exactly (`pages.yml:193`, `release.yml:126`).
- `AGENTS.md`: the line "One ESS release is pinned" (`:39`) names 0.99.26; so does the root's pin
  (`:171`, "It pins the release CI installs (`ess 0.99.22`)"), and the synthesis time of
  `check:fields` on the forge (`:182`, "synthesis 249 s on the forge with ess 0.99.22") is replaced
  by the time the pull request's CI run measures on 0.99.26.
- `scripts/check-ess-pin.sh` (run by `task check:scripts`) fails until all of these agree.
- `blocks/known-synthesis-refusals.txt`: its line for the binding `delete-record-on-approval`
  (`:8`) names the limit of ESS 0.99.22 (ESS-SYNTH-010). `scripts/check-blocks-conform.sh` fails
  when a listed binding has a synthesized scenario again (`:156-159`, "remove its line") and when
  its authored scenario does not pass (`:164-165`). If 0.99.26 synthesizes a scenario of the
  binding, the line is removed; otherwise its text names 0.99.26 and the refusal 0.99.26 gives.

### Files that record the release

The previous pin move, commit 39c4dd2c (0.99.19 to 0.99.22, 107 files), is the model. Beside the
`requires: ess` lines, the workflows, `AGENTS.md` and `CHANGELOG.md`, it rewrote these files because
they record the release or a digest over it; this move rewrites the same set:

- `blocks/ports.json` (`"ess": "ess 0.99.22"`; its digest starts with the `ess --version` line,
  `crates/agenticspec-sim/src/contract/ports.rs:1038`) and its copy `ui/views/examples/ports.json`.
- `ui/views/blocks.sources.sha256` (its first line is `ess --version: ess 0.99.22`).
- Every contract that records `ports_digest`: `ui/views/examples/*.contract.yaml`,
  `website/static/architectures/*.contract.yaml`, `website/static/catalog/*/*.contract.yaml`,
  `website/static/fields/coding/auto-merger.contract.yaml`; and the digests over them,
  `ui/views/examples/*.sources.sha256`.
- `bundles/*.yaml` (contract and bundle digests) and `bundles/sources.sha256`.
- `crates/agenticstudio/src/generated/{architecture,session,studio}/` and `ui/app/src/generated/`
  (`// @generated by ESS 0.99.22` and their `types-report.json`).
- `architectures/projections/workstation-ingress/` where its `source_digest` moves with
  `blocks/ess-inputs.yaml`.

Generators, in this order: `task ports:generate`, `task ui:panels`, `task ui:derive`,
`scripts/check-generated.sh --write` (`task generate`), `task projections:generate`,
`task operator:build`, `task bundles:generate`, `task catalog:generate`, `task docs:generate`.
`task operator:build` and `task catalog:generate` are expected to write nothing: the operator
digest (`scripts/operator-app.sh`) covers `ui/operator`, `ui/kit/src`, `ui/views/src` and
`ui/views/gallery/src/generated`, and a catalog digest (`website/static/catalog/*/sources.sha256`)
covers experiments, architectures and simulator sources; neither names the release or
`blocks/ports.json`. Each is run anyway, and a second run of the whole order changes nothing.

### The CI gate

The `gate` job of `.github/workflows/pages.yml` has `timeout-minutes: 30` (`:98`) and took about 30
minutes on a change to `blocks/` on 0.99.22. Its two suites are cached under keys that name the
release (`:210`, `:216`), so this pull request changes both keys and CI synthesizes both suites
cold, in one job.

The plan: measure cold synthesis locally first (Acceptance 3). If the cold times, added to the
rest of the gate, would take the CI job over its limit, this story fixes the cost, not the
timeout (AGENTS.md § Tests stay fast: an expensive product is made once, and raising a timeout is
not a fix). Accepted forms: a committed synthesized suite with a digest of its sources, which the
gate checks by digest and the `slow` lane regenerates and compares byte for byte; or synthesis
split from the gate run into a job of its own whose suite the gate reads. `timeout-minutes` stays
30.

### Upgrade notes, 0.99.23 to 0.99.26

- 0.99.23, not breaking. A creator search is answered from memory, and every suite keeps its bytes;
  two related-row arrangements are fixed: a guard comparing a related row's field with an input is
  decided on the row the scenario names (`head != input.head`), and a field copied from a related
  row at creation follows the row an arranging move points at. The first fix is the defect
  `packs/known-synthesis-defects.txt` lists
  (`agentic.scm.change.ApproveHead/outcome/review-of-other-head`, repro
  `design/ess-repro/synth-review-of-other-head/`): `scripts/check-blocks-conform.sh --path .` fails
  when a listed scenario passes, so the line is removed if it passes.
- 0.99.24, breaking:
  - Validation refuses an unquoted call, or an operator between facts on a `String`, that it read
    as a text literal. On 0.99.25, `ess specify validate` of `blocks`, `spec`, `studio` and the root
    answers `valid` with the same warnings as 0.99.22 (16 for `blocks`, 19 for the root): the tree
    holds no such form. The two guards with an operator (`blocks/3-capability/store.yaml:646`,
    `blocks/4-agent/harness.yaml:1304`, `revision + 1` and `depth + 1`) are on `Integer`. Checked
    again on 0.99.26 with the move.
  - `ess verify diff` writes `ess-diff/25`, only for a delta with a newtype re-wrapped onto a
    narrower base; another delta keeps its earlier format. The one reader of a delta here is
    `scripts/spec-diff.sh` (`task spec:diff`, `--self-test` run by `task check:scripts`). It reads
    `.changes[].id` and `.compatibility.{verdict,callers,readers,history,narrows}` and never
    `format`, so it reads `/25` unchanged; its self-test passes on the new release.
  - Other readers of an ESS format: `crates/agenticspec-sim/src/contract/suite.rs:18` matches the
    prefix `ess-conformance/` only, so a new suite version (0.99.25 opens `/66` and `/67`, used
    only by a view whose filter reads the caller) reads unchanged; the CI `Install ess` steps
    above. No crate reads `ess-diff`.
- 0.99.24 and 0.99.25 change generated Rust and Go: a startup obligation is named in `PLAN.md`,
  an `Optional` read under a presence guard and a declared conversion are generated, and from
  0.99.25 a row-set guard is decided. `task generate` runs, and `task check:generated` shows what
  moved. `scripts/check-generated.sh` holds 10 directories (`--list`): 6 written by `ess generate`
  and 4 by `agenticspec ui generate`. Of them `crates/agenticstudio/src/generated/` (`architecture`,
  `session`, `studio`) and `ui/app/src/generated/` move for certain, as each records the release
  (`@generated by ESS 0.99.22`); `generated/` and `crates/agenticspec-cli-contract/` move where
  0.99.24 and 0.99.25 change the code they generate.
- 0.99.25, not breaking: format `ess/39` (a related-row guard and a view filter read the caller).
  Not used here; `story:caller-checks-in-related-guards` raises the format.
- 0.99.26, not breaking: format `ess/40` (`split_part`; a bare word in a `when_related` predicate
  that names the related row or an input is refused from `ess/40` only). Not used here.
- From `ess/38` (0.99.18), a comparison over an `Optional` stored field with no `defined()` beside
  it is refused instead of warned; this story does not raise the format, so the 16 and 19 warnings
  stay warnings here.

### message-lifecycle.yaml

The authored scenario stays unless each of its checks is a synthesized scenario with the same
steps and the same expected outcome. It walks one message through several commands, which a
synthesized scenario of one outcome does not, so the expected result is that it stays. The
comments that say synthesis arranges no sent message (`channel.yaml:1330-1334`, the scenario's
header, and the R140 line of `CHANGELOG.md`) say what 0.99.26 does instead.

## Acceptance

1. `ess specify toolchain which` at the root prints `ess 0.99.26` with the reason `pin`, and
   `scripts/check-ess-pin.sh` prints 28 files requiring ess 0.99.26.
2. `.github/workflows/pages.yml` and `release.yml` install 0.99.26 with its published SHA-256, and
   their cache keys name `ess-0.99.26`; `AGENTS.md` names 0.99.26 on its pin line (`:39`) and for
   the root's pin (`:171`), and its synthesis time of `check:fields` on the forge (`:182`) is the
   one item 9's CI run measures on 0.99.26.
3. Before the move, on 0.99.22 at the base: the synthesis time of `task check:blocks` and
   `task check:fields` on a cold cache (empty `target/blocks-conform/` and
   `target/system-conform/`), one pool job each with its time named (`slot --timeout`), and the
   scenario count each prints. After the move, the same on 0.99.26. All four times and counts are
   written in this story's body.
4. The block suite on 0.99.26 counts at least the 0.99.22 count of item 3 plus 16, the net fall of
   R140's change (1286 → 1270): at least 1302 where item 3 counts 1286, the count of
   integration/2026-11-30-s. The scenario ids the 0.99.26 suite gains over the 0.99.22 one, and
   any it drops (each with its reason), are written here. Each outcome of `MarkDelivered`,
   `MarkRead`, `MarkReadInTurn` and `MarkLost` has a synthesized scenario, and none is refused
   ESS-SYNTH-004.
5. `blocks/scenarios/channel/message-lifecycle.yaml` stays in `blocks/ess-inputs.yaml`, or this
   story names each synthesized scenario that has its steps and expected outcome; the comments of
   the Outcome section are updated.
6. `packs/known-synthesis-defects.txt` lists exactly the scenarios 0.99.26's interpreter still
   fails, and `task check:fields` passes.
7. `scripts/spec-diff.sh --self-test` passes on 0.99.26.
8. The files of "Files that record the release" are regenerated with 0.99.26 by the generators in
   the order that section names (`task ports:generate`, `task ui:panels`, `task ui:derive`,
   `scripts/check-generated.sh --write`, `task projections:generate`, `task operator:build`,
   `task bundles:generate`, `task catalog:generate`, `task docs:generate`), and a second run of
   that order changes no file. These gates pass: `task check:blocks`, `task check:fields`,
   `task check:ports`, `task check:ui` (`agenticspec ui panels --check` included),
   `task check:generated`, `task check:projections`, `task check:operator`, `task check:bundles`,
   `task check:docs` and `task check:scripts`; `task check:app` (`ui/app/src/generated/` moves) and
   `task check:studio` (`crates/agenticstudio/src/generated/` moves); `task check:views` where
   `ui/views/gallery/src/generated/` moves.
9. The wall time of the CI `gate` job on the pull request is written in this story, beside about
   30 minutes on 0.99.22.
10. Where a synthesis time of item 3 is over 120 s, an issue on the ess repository names the
    commands that cost most and the time, and this story names that issue.
11. The test step: no test over 60 s, the step within 120 s.
12. `blocks/known-synthesis-refusals.txt` holds the line of `delete-record-on-approval` only if
    0.99.26 synthesizes no scenario of the binding, its text naming 0.99.26 and the refusal it
    gives; otherwise the line is gone. `scripts/check-blocks-conform.sh` (in `task check:blocks`)
    prints that each binding has a scenario.
13. The CI `gate` job of the pull request, with both suites synthesized cold (no cache hit on
    `blocks-conform-ess-0.99.26-…` or `system-conform-ess-0.99.26-…`), ends green within its
    limit, and `.github/workflows/pages.yml:98` still reads `timeout-minutes: 30`. Where item 3's
    cold times show it would not, the change of "The CI gate" that makes the suites once lands in
    this story first.

## Scope

- `ess-inputs.yaml`, `blocks/ess-inputs.yaml`, `studio/ess-inputs.yaml`,
  `crates/agenticspec-views/tests/fixtures/mini/blocks/ess-inputs.yaml`,
  `design/ess-repro/*/ess-inputs.yaml`, `scripts/fixtures/layers*/*/ess-inputs.yaml`.
- `.github/workflows/pages.yml`, `.github/workflows/release.yml` (and, where "The CI gate" needs
  it, the change that makes the suites once), `AGENTS.md` (`:39`, `:171`, `:182`).
- `packs/known-synthesis-defects.txt`, `blocks/known-synthesis-refusals.txt`.
- The comments on synthesis: `blocks/7-collaboration/channel.yaml` (`:1330-1334`),
  `blocks/scenarios/channel/message-lifecycle.yaml` (header), `CHANGELOG.md` (the R140 line).
- `CHANGELOG.md`, `## [Unreleased]`: one line for the move.
- Generated: the committed suites and pages the new release changes, `generated/`,
  `crates/agenticspec-cli-contract/`, and the files of "Files that record the release":
  `blocks/ports.json`, `ui/views/examples/` (`ports.json`, the contracts, `*.sources.sha256`),
  `ui/views/blocks.sources.sha256`, `website/static/architectures/`, `website/static/catalog/`,
  `website/static/fields/`, `bundles/` (with `bundles/sources.sha256`),
  `crates/agenticstudio/src/generated/{architecture,session,studio}/`, `ui/app/src/generated/`,
  `architectures/projections/workstation-ingress/`.
