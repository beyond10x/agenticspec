---
format: aep.planning-md/3
id: story:committed-synthesized-suites
kind: story
status: draft
title: The synthesized suites are made once, not per gate run
relations:
- depends_on: story:ess-pin-and-synthesis-time
scope:
- confidence: inferred
  path: .github/workflows/pages.yml
- confidence: inferred
  path: AGENTS.md
- confidence: inferred
  path: CHANGELOG.md
- confidence: inferred
  path: Taskfile.yml
- confidence: inferred
  path: scripts/check-blocks-conform.sh
revision: 6
---
# The synthesized suites are made once, not per gate run

## Problem

The gate synthesizes the block suite and the fields suite whenever their sources change and the
cache misses. On ESS 0.99.27 cold synthesis takes 369 s (blocks) and 427 s (fields) on the
workstation with 8 jobs, and on CI it is most of a gate job whose limit is 30 minutes: on 0.99.22
the batch s gate ran 30 minutes and was cut at its limit while saving caches. The rule "Tests stay
fast" of the beyond10x AGENTS.md names this shape: an expensive product made inside the test step.

## Outcome

The accepted form 1 of that rule: the synthesized suites are committed files with the digest of
their sources (blocks/: `ess-inputs.yaml` and every file it lists, the ESS release; packs/: the
same for the root). A fast check compares the digest; `check:blocks` and `check:fields` run the
committed suite against the interpreted target and do not synthesize. Full synthesis runs in a
lane named `slow`, only when the sources' digest differs from the committed one, and compares
bytes with the committed suite.

- `task suites:generate` writes both suites and their digests (one pool job, named timeout).
- `task check:suites` (fast): the digest of the sources equals the committed digest; a changed
  source without a regenerated suite fails, naming the task to run.
- `check:blocks` / `check:fields` read the committed suites.
- CI: the gate job runs the fast check and the committed suites; a `slow` job synthesizes and
  compares bytes only when the sources changed (path filter or digest compare), with its own
  timeout no higher than the gate's.
- The known-refusal and known-defect lists are checked against the committed suite as today.

## Acceptance

1. `task check:blocks` on a clean tree with unchanged sources runs no synthesis (its log has no
   `ess verify conform synthesize`) and passes the committed scenario count (1319 at 0.99.27).
2. Editing one block file without `task suites:generate` makes `task check:suites` fail, naming
   the suite and the task.
3. `task suites:generate` followed by `git diff --exit-code` on a second run is empty.
4. The CI gate job of a pull request that changes no block or pack source ends under 15 minutes.
5. The `slow` job of a pull request that changes a block source synthesizes both suites and fails
   on a byte difference from the committed suites.
6. Committed suite size is stated in the pull request; if a suite exceeds 20 MB, it is stored
   compressed and the check reads it so.

## Scope

Taskfile.yml, scripts/check-blocks-conform.sh, scripts/check-fields.sh (or the script check:fields
runs), .github/workflows/pages.yml, AGENTS.md (the gate lanes), the committed suites under
`blocks/suite/` and `packs/suite/` (paths decided in implementation), CHANGELOG.md.
