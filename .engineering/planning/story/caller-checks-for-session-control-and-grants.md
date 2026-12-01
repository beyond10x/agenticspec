---
format: aep.planning-md/3
id: story:caller-checks-for-session-control-and-grants
kind: story
status: draft
title: 'Caller checks for session control and grants: an actor with credential attributes first (R136, R139)'
summary: Refuse a requested_by, grantor, revoker or delegator other than the caller, once an actor declares the principal it acts as
relations:
- decomposes: epic:building-blocks
- depends_on: story:caller-checks-in-related-guards
- informed_by: story:delegated-session-control
- informed_by: story:approver-rule
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: blocks/1-principals/delegation.yaml
- confidence: cited
  path: blocks/4-agent/harness.yaml
- confidence: cited
  path: blocks/6-governance/authority.yaml
- confidence: cited
  path: blocks/9-composition/architecture.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/scenarios
revision: 3
---
## Problem

`ess-blocker:caller-in-related-guard` names two parts that `story:delegated-session-control`
(R136) and `story:approver-rule` (R139) left out and that `story:caller-checks-in-related-guards`
does not build:

- R136: `EndSession` and `RecordRestart` do not refuse a `requested_by` that is neither the
  session's own principal nor the delegate of an active `ControlSession` delegation of it
  (UNMAPPED, `blocks/4-agent/harness.yaml:1440-1445`).
- R139: no command refuses a grantor, revoker or delegator other than the caller
  (`GrantAuthority`, `RevokeGrant`, `GrantDelegation` in R139's text; the UNMAPPED note at
  `blocks/1-principals/delegation.yaml:16-20` adds `ActUnderDelegation`, `DelegateOnward` and
  `RevokeDelegation`, whose acting principal is a field of the request).

The guard form exists: `ess/39` (0.99.25) reads `caller.<attribute>` in a `when_related`
predicate and a row set's `where:`, against a field of the same declared type; `when_subject`
reads it from `ess/16`. What is missing is a caller to read: ESS refuses an attribute that an actor
whose `may` names the command does not declare (`conflicting_declaration`, ess
`website/docs/reference/spec-versions.md:82`), and no actor that may invoke these commands
declares one:

- `EndSession`, `RecordRestart`, `GrantDelegation`, `DelegateOnward` and `ActUnderDelegation` are
  named by no actor's `may`.
- `GrantAuthority` and `RevokeGrant`: `agentic.authority.Steward`
  (`blocks/6-governance/authority.yaml:420-434`) declares no attribute.
- `RevokeDelegation`: `agentic.architecture.Deployer` (`blocks/9-composition/architecture.yaml:638-658`)
  declares `party` and `party_kind`, no principal.

So each part needs an actor with credential attributes first. The R136 note also names
ESS-COMMAND-009 (one kind of related row per command); it is checked on the pinned release before
the guard is written.

## Outcome

- Each command above is named by the `may` of an actor whose credential declares the principal it
  acts as (`principal: agentic.shared.PrincipalId`, as `agentic.channel.Participant` declares it,
  `blocks/7-collaboration/channel.yaml:697-702`).
- R136: `EndSession` and `RecordRestart` refuse a `requested_by` that is neither the caller's
  principal acting for itself nor the delegate of an active `ControlSession` delegation of the
  session.
- R139: each grant, revocation and delegation refuses a grantor, revoker or delegator other than
  the caller's principal.
- The UNMAPPED notes at `harness.yaml:1440-1445` and `delegation.yaml:16-20` name only what stays
  unmapped.

Each new refusal breaks a caller that names another principal than its own: a `**Breaking:**`
entry in `CHANGELOG.md` each.

## Acceptance

1. Every command of the Problem is named by the `may` of an actor that declares `principal`;
   `ess specify validate --path blocks --strict-requires` and `--path .` answer `valid`.
2. An authored scenario: `EndSession` and `RecordRestart` by a caller whose principal is neither
   the session's principal nor an active `ControlSession` delegate of it are refused; by the
   session's principal and by such a delegate they are accepted.
3. An authored scenario per command of R139: a grantor, revoker or delegator other than the
   caller's principal is refused; the caller's own is accepted.
4. The UNMAPPED notes name no ESS-COMMAND-003 for these parts.
5. `CHANGELOG.md`, `## [Unreleased]`: an Added line naming R136 and R139 and the `**Breaking:**`
   entries.
6. The gates of `story:caller-checks-in-related-guards` Acceptance 24 pass; the test step: no
   test over 60 s, the step within 120 s.

## Scope

- `blocks/4-agent/harness.yaml`, `blocks/1-principals/delegation.yaml`,
  `blocks/6-governance/authority.yaml`, `blocks/9-composition/architecture.yaml` (the actors).
- Authored scenarios under `blocks/scenarios/`, listed in `blocks/ess-inputs.yaml`.
- `CHANGELOG.md`.
- Generated, in the order `story:caller-checks-in-related-guards` lists under Scope.

## Not in this story

- The format raise to `ess/39`: `story:caller-checks-in-related-guards`, which this story depends
  on.
