---
format: aep.planning-md/3
id: story:system-suite-ci-cache
kind: story
status: implemented
title: The gate restores the synthesized suite of the whole system from the forge's cache
relations:
- decomposes: epic:building-blocks
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T21:15:48Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T21:15:49Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T22:41:42Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

The `Repository gate` job of `pages.yml` took 17m37s on PR 64 (run 46309004672). Its step
"Run the repository gate" took 16m58s; the largest share was `check:fields`, 363 s, of which
`scripts/check-blocks-conform.sh --path .` synthesized the suite of the whole system afresh in
249 s (1122 scenarios, ess 0.99.22). The suite of `blocks/` is restored from the forge's cache and
ran in seconds; the suite of the whole system had no cache on the forge, so every run paid the
synthesis. The organization's rule: an expensive product is made once per state of its sources.

Other steps of that run, for the record: `check:site` 146 s (site built in 13 s, gates and ratchet
103 s of wall time, inside its 120 s), `check:app` 88 s, `check:views` 76 s, `check:studio` 64 s,
the test step 74 s (nextest 958 passed in 46 s, inside its 120 s).

## Outcome

`pages.yml` restores `target/system-conform/` from the forge's cache, keyed by the ESS release and
the files the suite is made of (`ess-inputs.yaml`, `blocks/`, `packs/`,
`scripts/check-blocks-conform.sh`), as it does for `target/blocks-conform/`. A gate run whose
sources match a cached suite runs `check:fields` without synthesis.

## Acceptance

On the forge, the second gate run over the same sources prints no
`check-blocks-conform: synthesized` line for `--path .`, and `check:fields` takes under 120 s.

## Scope

- `.github/workflows/pages.yml`: the cache step.
- `AGENTS.md`, `scripts/check-blocks-conform.sh`: the measured synthesis time.

## Delivered

PR #66, merge 658f9d7. The first run on `main` (run 46315498387) missed both caches, since a cache
saved on a pull request's ref is not readable from `main`: it synthesized `blocks/` in 205 s and the
whole system in 221 s (gate 20m09s) and saved both. The rerun of its gate job on the same commit
restored both (`check-blocks-conform: suite … from the cache`), printed no `synthesized` line, and
ran `check:fields` in 116 s, of which 109 s were the first `cargo build`; the gate took 13m35s.
