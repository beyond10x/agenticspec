// The findings rule over ux/findings: every record has the header fields of SKILL.md § 5 and
// filed_in (closed_in once closed), its evidence is in the repository, and every closed S1 or S2
// finding has a regression asset that exists. It reads only files and runs in the gates project.

import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { UX } from './scenarios.ts';

const ROOT = fileURLToPath(new URL('../../../', import.meta.url));

const FIELDS = [
  'id',
  'title',
  'class',
  'severity',
  'metric',
  'status',
  'found_by',
  'found_on',
  'evidence_recording',
  'evidence_screenshot',
  'evidence_lines',
  'regression_asset',
  'filed_in',
  'closed_in',
];

/** The paths a record's evidence names: a directory and a file with an extension. */
const PATH = /\b(?:ux|ui|target|website|crates)\/[\w./@+-]*\.(?:json|jpe?g|png|md|ts|vue|log|txt)\b/g;

test('every finding record has its fields and evidence, and every closed S1 or S2 a regression asset', () => {
  const dir = `${UX}findings`;
  const files = existsSync(dir) ? readdirSync(dir).filter((f) => /^UXF-\d{3}\.md$/.test(f)) : [];
  const problems: string[] = [];
  for (const f of files) {
    const head = readFileSync(`${dir}/${f}`, 'utf8').split('\n\n')[0];
    const fields = Object.fromEntries(
      head
        .split('\n')
        .map((l) => /^([a-z_]+):\s*(.*)$/.exec(l))
        .filter((m): m is RegExpExecArray => !!m)
        .map((m) => [m[1], m[2].trim()]),
    );
    for (const k of FIELDS) if (!(k in fields)) problems.push(`${f}: no ${k}`);
    if (fields.id !== f.replace(/\.md$/, '')) problems.push(`${f}: id ${fields.id}`);
    if (!/^R-\d{2}$/.test(fields.filed_in ?? '')) problems.push(`${f}: filed_in ${fields.filed_in} is not R-nn`);
    if (fields.status === 'closed' ? !/^R-\d{2}$/.test(fields.closed_in ?? '') : (fields.closed_in ?? '') !== '')
      problems.push(`${f}: status ${fields.status} with closed_in "${fields.closed_in}"`);
    // Evidence a later round can overwrite or that was never kept cannot be recomputed (T18 of R-03).
    for (const k of ['evidence_recording', 'evidence_screenshot']) {
      for (const p of (fields[k] ?? '').match(PATH) ?? []) if (!existsSync(`${ROOT}${p}`)) problems.push(`${f}: ${k} names ${p}, which is not in the repository`);
    }
    const closed = fields.status === 'closed';
    if (closed && (fields.severity === 'S1' || fields.severity === 'S2')) {
      const asset = (fields.regression_asset ?? '').split(/[\s#]/)[0];
      if (!asset || asset === 'none') problems.push(`${f}: closed ${fields.severity} without a regression asset`);
      else if (!existsSync(`${ROOT}${asset}`)) problems.push(`${f}: regression asset ${asset} does not exist`);
    }
  }
  expect(problems).toEqual([]);
});
