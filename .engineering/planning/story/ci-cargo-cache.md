---
format: aep.planning-md/3
id: story:ci-cargo-cache
kind: story
status: active
title: The gate restores compiled dependencies from the forge's cache
relations:
- decomposes: epic:building-blocks
scope:
- confidence: cited
  path: .github/workflows/pages.yml
- confidence: cited
  path: CHANGELOG.md
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T22:41:42Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T22:41:43Z", actor: "human:operator", revision: 3}
---
## Problem

The gate compiles the workspace's dependencies afresh on every forge run. On `main` 658f9d7
(run 46315498387, rerun job 141518097293) the first `cargo build --locked -p agenticspec`, inside
`check:fields`, took 109 s of that step's 116 s; on PR 64 it took about 107 s. The dependencies
change only with `Cargo.lock` and the pinned rustc.

## Outcome

The gate restores `~/.cargo` and the compiled dependencies in `target/` from the forge's cache
(`Swatinem/rust-cache`, pinned by commit, keyed by rustc and `Cargo.lock`). Runs on `main` save
it; a pull request reads the cache of `main`.

## Acceptance

On the forge, the second gate run on `main` after the change restores the cache (`Cache restored
from key: v0-rust-…`), and the first `cargo build` in `check:fields` takes under 30 s.

## Scope

- `.github/workflows/pages.yml`: the cache step.
- `CHANGELOG.md`.
