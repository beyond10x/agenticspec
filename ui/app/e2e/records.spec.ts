// The findings rule over ux/findings: every record has the header fields of SKILL.md § 5 and
// filed_in (closed_in once closed), a found_on of A, B or both, its evidence is in the repository,
// and every closed S1 or S2 finding has a regression asset that exists. The rule is
// round-lib.ts `recordProblems`, held by round-lib.test.ts. It reads only files and runs in the
// gates project.

import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { recordProblems } from './round-lib.ts';
import { adapter, card, CHECKS, UX } from './scenarios.ts';

const ROOT = fileURLToPath(new URL('../../../', import.meta.url));

test('every finding record has its fields and evidence, and every closed S1 or S2 a regression asset', () => {
  const dir = `${UX}findings`;
  const files = existsSync(dir) ? readdirSync(dir).filter((f) => /^UXF-\d{3}\.md$/.test(f)) : [];
  const problems = files.flatMap((f) => recordProblems(f, readFileSync(`${dir}/${f}`, 'utf8'), (p) => existsSync(`${ROOT}${p}`)));
  expect(problems).toEqual([]);
});

// T36 of R-06: every expectation of every card names what checks it (scenarios.ts CHECKS), so the
// report can name the ones no check reaches.
test('every expectation of every card names what checks it', () => {
  const problems: string[] = [];
  for (const name of adapter.scenarios) {
    const want = card(name).expectations ?? [];
    const got = CHECKS[name] ?? [];
    if (got.length !== want.length) problems.push(`${name}: ${want.length} expectations, ${got.length} checks`);
    for (const c of got) if (!/^(truth|completion|gate \d|none: .+)/.test(c)) problems.push(`${name}: "${c}" names no check`);
  }
  expect(problems).toEqual([]);
});
