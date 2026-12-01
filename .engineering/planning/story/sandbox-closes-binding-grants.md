---
format: aep.planning-md/3
id: story:sandbox-closes-binding-grants
kind: story
status: draft
title: A sandbox's secrets and egress close the binding grants of the part it holds
summary: 'R167, R168: a binding secret or an egress to a name outside the document, for a part a sandbox holds, must be named in that sandbox''s lists'
relations:
- decomposes: epic:architecture-deployment
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/agenticspec-docs/src/arch.rs
- confidence: cited
  path: crates/agenticspec-sim/src/deploy/grants.rs
- confidence: cited
  path: crates/agenticspec-sim/tests/cases
- confidence: cited
  path: docs/deployment.md
revision: 6
---
## Problem

An adopter's design states that a sandbox's `secrets` and `egress` are the whole of what the
sandboxed part may read and reach. agenticspec 0.8.0 checks only one direction of each list at
admission (`deploy bundle`):

- `secrets`: a secret the sandbox names must be declared by a part of its holder's unit
  (`secret_undeclared`, `crates/agenticspec-sim/src/deploy/grants.rs:477-497`). A binding that
  gives the holder a second secret (`parts.worker.secrets: [bridge-token, gitlab-token]` beside a
  sandbox with `secrets: [bridge-token]`) is admitted (R167).
- `egress`: an endpoint without ingress that the sandbox names must have a binding egress from its
  holder (`egress_undeclared`, `grants.rs:458-476`). A binding egress from the holder to a name
  outside the document that the sandbox does not name (`{to: github, address: "github.com:443"}`)
  is admitted, and the bundle grants it (R168).

The holder is the part the sandbox's `per` names, else the parts of the sandbox's own unit
(`sandbox_holders`, `grants.rs:424-434`). A binding egress to a name outside the document is a
documented feature (docs/deployment.md, "Secrets and egress"; `named: true` in the bundle) and
stays for every part no sandbox holds, and for a sandbox that declares no `egress`.

Both requests come from one adopter, confirmed against the 0.8.0 binary. A third finding of the
same adopter, an architecture with no authority part where no tool call carries `under:`, is not
taken: an architecture without governance is valid in agenticspec, and `ungoverned_tool_call`
applies only to a part whose other calls are under an authority. That rule is the adopter's own
gate.

## Outcome

At admission, for each sandbox part and each of its holders:

- When the sandbox declares `secrets`: every secret the binding declares for the holder
  (`parts.<holder>.secrets`) is named in the sandbox's `secrets`. Else `secret_undeclared`, naming
  the sandbox, the holder and the secret.
- When the sandbox declares `egress`: every binding egress `to:` of the holder that is no part of
  the document is named in the sandbox's `egress`. Else `egress_undeclared`, naming the sandbox,
  the holder and the destination.
- A sandbox without `secrets` (or without `egress`) keeps 0.8.0's behaviour for that list.
- A binding egress from the holder to a part of the document is not affected: links already decide
  it.

## Acceptance

- `agenticspec deploy bundle` on an architecture whose sandbox declares `secrets: [bridge-token]`
  and a binding with `parts.<holder>.secrets: [bridge-token, gitlab-token]` exits with
  `secret_undeclared` naming `gitlab-token`; with `[bridge-token]` it writes the bundle.
- The same with a sandbox `egress: [bridge]` (an endpoint) and a binding egress
  `{to: github, address: "github.com:443"}` from the holder: `egress_undeclared` naming `github`;
  without that entry the bundle is written.
- A sandbox with no `secrets` and no `egress` admits both bindings as 0.8.0 does.
- Every committed bundle and doc example still admits, or is changed in this story and listed in
  `CHANGELOG.md` under Breaking.

## Scope

- `crates/agenticspec-sim/src/deploy/grants.rs` (`sandbox_grants`)
- `crates/agenticspec-sim/tests/cases` (a case per rule and one per unchanged default)
- `docs/deployment.md` (the `secret_undeclared` and `egress_undeclared` rows)
- `crates/agenticspec-docs/src/arch.rs` (the sandbox `secrets` and `egress` sentence)
- `CHANGELOG.md`

## Breaking

A binding admitted by 0.8.0 is refused when its sandbox declares `secrets` or `egress` and the
binding gives the holder more. Each committed example under `bundles/` and `architectures/` is
checked in the story.

## Not in this story

- Requiring an authority over every tool call (the adopter's third finding, above).
