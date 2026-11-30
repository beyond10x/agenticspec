---
format: aep.planning-md/3
id: story:binding-target-ingress
kind: story
status: implemented
title: A binding names how the target serves ingress, and the bundle carries it
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: inferred
  path: bundles
- confidence: cited
  path: crates/agenticspec-sim/src/deploy/binding.rs
- confidence: cited
  path: crates/agenticspec-sim/tests/cases
- confidence: cited
  path: docs/deployment.md
revision: 11
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T13:54:43Z", actor: "human:operator", revision: 8}
- {from: "proposed", to: "active", at: "2026-11-30T13:54:43Z", actor: "human:operator", revision: 9}
- {from: "active", to: "implemented", at: "2026-11-30T14:04:14Z", actor: "human:operator", revision: 11, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

An adopter's consumer request, accepted by the owner on 2026-11-30: a deployment binding names how
the target cluster serves Ingress objects, and the bundle carries that to the translator. cloudspec
(8480d9bd, its PR #83) reads `target.ingress` from a binding: `none`, or `{class: <name>}`. Its
checks `ingress_not_served` and `forward_unrouted` turn on it.

agenticspec refuses it today. `binding::problems(binding, arch)` accepts only `isolation`, `images` and
`network_policy` under `target:` and refuses every other key as `target: unknown key`
(`crates/agenticspec-sim/src/deploy/binding.rs:184-204`), so `deploy bundle` fails on a binding
that names `ingress`, and cloudspec's two checks cannot be driven from an architecture.

The bundle already embeds the binding document, `target:` included
(`bundles/orchestrator-workers.local.yaml:434-435`), so a key the check admits reaches the bundle.

## Outcome

`target.ingress` is a key of the binding: `none`, or a mapping with exactly one key `class`, a
non-empty string without whitespace, as cloudspec refuses a class with whitespace (cloudspec 8480d9bd `generate.rs:1471-1486`). `deploy bundle` passes it through unchanged into the bundle's binding document.
A binding without it bundles as today, byte for byte. Any other form is refused with
`target: ingress is none or {class: <name>}`. agenticspec gives the class no meaning of its own:
it is the target's name for its ingress controller.

## Acceptance

1. `binding::problems(binding, arch)` (test in `crates/agenticspec-sim/tests/cases/deploy.rs` or a new
   `deploy_ingress.rs`) accepts `target: {ingress: none}` and `target: {ingress: {class: traefik}}`
   with no refusal.
2. It refuses each of `ingress: {}`, `ingress: {class: ""}`, `ingress: {class: 1}`,
   `ingress: {class: traefik, port: 80}`, `ingress: {class: "a b"}` and `ingress: public` with the
   message
   `target: ingress is none or {class: <name>}`.
3. `agenticspec deploy bundle` on a committed architecture with a binding that adds
   `target: {ingress: {class: traefik}}` exits 0, and the written bundle holds
   `binding.document.target.ingress` = `{class: traefik}`; with `ingress: none` it holds `none`.
4. Every committed bundle keeps its bytes (`task slow:bundles`), and `task bundles:generate` then
   `task check:bundles` pass.
5. `docs/deployment.md`, the `target` row of the binding table, names `ingress` with both forms.
6. Evidence outside the gate, recorded in the pull request, with cloudspec at 8480d9bd on the
   bundle of item 3: `cloudspec generate kubernetes --from <bundle>` writes
   `ingressClassName: traefik` on the Ingress it writes; with `ingress: none`,
   `cloudspec check kubernetes --dir <dir with an Ingress> --declared <bundle>` exits 1 naming
   `ingress_not_served`.
7. `task test`, `task check:rust` and `task check:docs` pass. The test step: no test over 60 s,
   the step within 120 s.

## Scope

- `crates/agenticspec-sim/src/deploy/binding.rs` (the `target` match)
- `crates/agenticspec-sim/tests/cases/` (one test module)
- `bundles/sources.sha256` (generated)
- `docs/deployment.md`, `CHANGELOG.md`

## Not in this story

- Generating an Ingress object or routing: that is the translator's (cloudspec's) work.
- Checking the class against the cluster: agenticspec does not see the cluster.
