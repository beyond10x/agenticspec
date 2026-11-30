---
format: aep.planning-md/3
id: story:message-origin-checks
kind: story
status: proposed
title: A message's delegation, proof and read turn are checked
relations:
- decomposes: epic:building-blocks
- informed_by: story:governance-types
scope:
- confidence: cited
  path: blocks/7-collaboration/channel.yaml
- confidence: cited
  path: blocks/scenarios/channel
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:37Z", actor: "human:operator", revision: 2}
---
## Problem

R140 (adopter's R5, G34, G8): an adopter modelling an operations setup, read against main 658f9d7.
A message that says it is proven or sent under a delegation is recorded as such without any check,
and the turn that "read" it is taken from the caller. Example: a peer session sends a message with
`proof: ClientRecord` and the operator's delegation id; it is recorded as the owner's.

- `proof` and `delegation_id` are unchecked inputs (`Proof` UNMAPPED,
  `blocks/7-collaboration/channel.yaml:65-75`; delegate-is-other-party UNMAPPED, `:153-154`).
- `received_in_turn: input.turn_id` (`channel.yaml:1072`).

A proof that counts only once a verifier attested it is `story:governance-types` gap 7; this story
names its record and takes the two checks that gap does not.

## Outcome

- `SendMessage` and `PostMessage` refuse a `delegation_id` whose delegate is not the caller
  (`NotTheDelegate`).
- Entity `ProofCheck` (message, post or answer; proof; marks: `List<Name>`; checked_by;
  checked_at); a message counts as proven only with a `ProofCheck`.
- `MarkRead` refuses a turn that is not a turn of the reading party's session
  (`TurnNotTheReaders`).

## Acceptance

- Scenario `delegation-not-the-callers`: D holds O's delegation; P (not D) sends naming it: refused
  `NotTheDelegate`.
- Scenario `read-in-another-turn`: R marks message M read with a turn of session S' that is not
  R's: refused `TurnNotTheReaders`.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass.
