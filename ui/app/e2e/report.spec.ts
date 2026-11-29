// The round report: reads target/ux/measure/<round>[-<phase>] (written by e2e/measure.spec.ts) and
// writes ux/rounds/<UX_ROUND>/report.md, round.json, raw/ (every run file), shots/ (the completion
// frames at the first gating viewport, the worst moments, the A and B frames of an open decision
// and a contact sheet per theme) and the round's row of ux/rounds/trend.md. With UX_PHASE=after the
// files are report-after.md, round-after.json, raw-after/ and shots-after/, and "what moved"
// compares with the round's own first measure. Run by ux/round.sh; not part of task check.

import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { test } from '@playwright/test';
import type { Run } from './measure.spec.ts';
import { cell, coverage, decisionRows, splitChanged, measureDir, moved, openAt, pickWorst, problemKey, problemNodes, runId, scrolls, summed, TREND_HEAD, trendRow, worstShot, type Entry, type FindingHead, type RoundSummary, type RunSummary } from './round-lib.ts';
import { adapter, card, CHECKS, OUT, UX, variants } from './scenarios.ts';

const ROOT = fileURLToPath(new URL('../../../', import.meta.url));
const ROUND = process.env.UX_ROUND ?? '';
const PHASE = process.env.UX_PHASE ?? '';
const DIR = `${OUT}${measureDir(ROUND, PHASE)}`;
const SUFFIX = PHASE ? `-${PHASE}` : '';

const vpName = (v: { width: number; height: number }) => `${v.width}x${v.height}`;

function findings(): (FindingHead & { title: string; found_on: string })[] {
  const dir = `${UX}findings`;
  if (!existsSync(dir)) return [];
  return readdirSync(dir)
    .filter((f) => /^UXF-\d{3}\.md$/.test(f))
    .sort()
    .map((f) => {
      const head = readFileSync(`${dir}/${f}`, 'utf8').split('\n\n')[0];
      const get = (k: string) => new RegExp(`^${k}:\\s*(.*)$`, 'm').exec(head)?.[1]?.trim() ?? '';
      return { id: get('id'), severity: get('severity'), status: get('status'), title: get('title'), found_on: get('found_on'), filed_in: get('filed_in'), closed_in: get('closed_in') };
    });
}

// A run completes when its target is in view and right; it is clean when no moment had a layout or
// axe problem; it passes when both hold.
const completes = (r: Run) => r.completion.seen === 1 && r.completion.right;
const clean = (r: Run) => r.moments.every((m) => m.problems.length === 0);
const ok = (r: Run) => completes(r) && clean(r);
const distinct = (r: Run) => new Set(r.moments.flatMap((m) => m.problems.map(problemKey))).size;
const label = (r: { scenario: string; variant?: string; viewport: string; theme: string }) =>
  `${r.scenario}${r.variant === 'B' ? ' on B' : ''} ${r.viewport} ${r.theme}`;

/** The runs and metric cells of a round.json, for "what moved"; old files carry no variant and no scrolls. */
function summary(j: {
  runs: { scenario: string; variant?: string; viewport: string; theme: string; completion: { seen: number; right: boolean }; problems: string[]; log: string[] }[];
  metrics: Record<string, Record<string, number>>;
}): RoundSummary {
  return {
    runs: j.runs.map(
      (r): RunSummary => ({
        id: label(r),
        complete: r.completion.seen === 1 && r.completion.right,
        clean: r.problems.length === 0,
        scrolls: scrolls(r.log),
        problems: new Set(r.problems.map((p) => problemKey(p.replace(/^[^:]+: /, '')))).size,
      }),
    ),
    metrics: j.metrics,
  };
}

test('write the round report', async ({ page }) => {
  test.skip(!/^R-\d{2}$/.test(ROUND), 'UX_ROUND=R-nn is not set');
  test.setTimeout(60_000);
  const all: Run[] = readdirSync(DIR)
    .filter((f) => f.endsWith('.json'))
    .map((f) => JSON.parse(readFileSync(`${DIR}${f}`, 'utf8')) as Run)
    .sort((a, b) => a.scenario.localeCompare(b.scenario) || a.variant.localeCompare(b.variant) || b.viewport.width - a.viewport.width || a.theme.localeCompare(b.theme));
  const rdir = `${UX}rounds/${ROUND}/`;
  const shots = `shots${SUFFIX}`;
  const raw = `raw${SUFFIX}`;
  mkdirSync(`${rdir}${shots}`, { recursive: true });
  rmSync(`${rdir}${raw}`, { recursive: true, force: true });
  mkdirSync(`${rdir}${raw}`, { recursive: true });
  // The commit and the uncommitted files, by name and split into the app and the round's tools and
  // cards (T28 of R-05): a change of the tools or the cards moves numbers that the app did not move.
  // ux/round.sh writes them before the build (T32 of R-06); without that file, the worktree now.
  const stateFile = `${OUT}measure/${ROUND}${SUFFIX}.state`;
  const state = existsSync(stateFile)
    ? readFileSync(stateFile, 'utf8').split('\n')
    : [
        execFileSync('git', ['rev-parse', '--short', 'HEAD'], { cwd: ROOT }).toString().trim(),
        ...execFileSync('git', ['status', '--porcelain', '--', 'ui', 'ux', ':!ux/rounds', ':!ux/findings'], { cwd: ROOT }).toString().split('\n'),
      ];
  const commit = state[0];
  const changed = state
    .slice(1)
    .map((l) => l.slice(3).trim())
    .filter(Boolean);
  const { app, fixtures, tools } = splitChanged(changed);
  // Dirty means the app itself (T39 of R-07): a unit test or a tool does not change the bundle.
  const dirty = app.length ? ' with uncommitted changes' : changed.length ? ' unchanged (uncommitted files outside the app only)' : '';
  const date = new Date().toISOString().slice(0, 10);
  const want = variants().length * (adapter.gating_viewports.length + adapter.measured_viewports.length) * adapter.themes.length;
  if (all.length !== want) throw new Error(`${all.length} measured runs, the adapter names ${want}`);

  // Every run file is kept with the round (T18 of R-03): a later round cannot overwrite it.
  for (const r of all) copyFileSync(`${DIR}${runId(r.scenario, r.variant, r.viewport, r.theme)}.json`, `${rdir}${raw}/${runId(r.scenario, r.variant, r.viewport, r.theme)}.json`);

  const runs = all.filter((r) => r.variant === 'A');
  const bruns = all.filter((r) => r.variant === 'B');
  const gating = runs.filter((r) => r.gating);
  const measured = runs.filter((r) => !r.gating);

  // Distinct problems by key (rule or element), with where they were seen and the most nodes; A's
  // in the report's own sections and the trend, B's in the decision's section.
  const problemsOf = (rs: Run[]) => {
    const out = new Map<string, { where: Set<string>; nodes: number }>();
    for (const r of rs) {
      for (const m of r.moments) {
        for (const p of m.problems) {
          const key = problemKey(p);
          const e = out.get(key) ?? { where: new Set<string>(), nodes: 0 };
          e.where.add(`${r.scenario} ${vpName(r.viewport)} ${r.theme}${r.gating ? '' : ' (measured)'}`);
          e.nodes = Math.max(e.nodes, problemNodes(p));
          out.set(key, e);
        }
      }
    }
    return out;
  };
  const problems = problemsOf(runs);
  const listProblems = (ps: Map<string, { where: Set<string>; nodes: number }>) => {
    if (!ps.size) lines.push('none');
    for (const [p, e] of [...ps.entries()].sort((a, b) => b[1].where.size - a[1].where.size)) {
      lines.push(`- ${p}${e.nodes > 1 ? ` (up to ${e.nodes} nodes)` : ''} (${e.where.size}: ${[...e.where].sort().join(', ')})`);
    }
  };

  // Shots: completion frames at the first gating viewport, the worst moments, the decision's
  // frames, contact sheets.
  const first = vpName(adapter.gating_viewports[0]);
  const copy = (shot: string, as = shot) => {
    copyFileSync(`${DIR}shots/${shot}`, `${rdir}${shots}/${as}`);
    return `${shots}/${as}`;
  };
  const completions = runs.filter((r) => vpName(r.viewport) === first).map((r) => ({ r, shot: copy(r.moments[r.moments.length - 1].shot) }));
  // One slot per defect and per run group (T24 of R-04): the defect of a moment is the run not
  // completing, else the set of its problem keys.
  const worst = pickWorst(
    all.flatMap((r) =>
      r.moments.map((m) => {
        const misses = m.label === 'completion' && !completes(r);
        return {
          r,
          m,
          gating: r.gating,
          group: `${r.scenario}${r.variant} ${vpName(r.viewport)}`,
          defect: misses ? `${r.scenario}${r.variant} does not complete` : [...new Set(m.problems.map(problemKey))].sort().join(' + '),
          weight: m.problems.length + (misses ? 10 : 0),
        };
      }),
    ),
    6,
  ).map((x) => ({ ...x, shot: copy(worstShot(x.m)) }));

  // Contact sheets per theme (T11 of R-01): contact-<theme>.jpg holds the key moments (SKILL.md
  // § 3.2), every moment of every scenario at the first gating viewport, one scenario a row;
  // contact-<theme>-completion.jpg the completion frame of every run at every viewport.
  const figure = (shot: string, caption: string) =>
    `<figure><img src="data:image/jpeg;base64,${readFileSync(`${DIR}shots/${shot}`).toString('base64')}"><figcaption>${caption}</figcaption></figure>`;
  const sheet = async (title: string, rows: string[][], cols: number, path: string) => {
    await page.setViewportSize({ width: 1800, height: 1000 });
    await page.setContent(
      `<style>body{margin:16px;font:13px system-ui;background:#fff;color:#111}main{display:grid;grid-template-columns:repeat(${cols},1fr);gap:16px}figure{margin:0}img{width:100%;height:360px;object-fit:contain;object-position:top;border:1px solid #ccc;background:#eee}figcaption{margin-top:4px}</style><h1>${title}</h1><main>${rows.map((r) => r.join('') + '<figure></figure>'.repeat(Math.max(0, cols - r.length))).join('')}</main>`,
    );
    await page.screenshot({ path, type: 'jpeg', quality: 75, fullPage: true });
  };
  for (const theme of adapter.themes) {
    const frames = runs.filter((r) => r.theme === theme);
    const key = frames.filter((r) => vpName(r.viewport) === first);
    const cols = Math.max(1, ...key.map((r) => r.moments.length));
    await sheet(
      `${ROUND}${SUFFIX} contact sheet, ${theme} theme: key moments at ${first}`,
      key.map((r) => r.moments.map((m) => figure(m.shot, `${r.scenario} · ${m.label}${m.problems.length ? ' · problems' : ''}`))),
      cols,
      `${rdir}${shots}/contact-${theme}.jpg`,
    );
    const done = frames.map((r) =>
      figure(r.moments[r.moments.length - 1].shot, `${r.scenario} · ${vpName(r.viewport)}${r.gating ? '' : ' (measured)'}${completes(r) ? '' : ' · does not complete'}${clean(r) ? '' : ' · problems'}`),
    );
    await sheet(`${ROUND}${SUFFIX} contact sheet, ${theme} theme: completion frames`, [done], 3, `${rdir}${shots}/contact-${theme}-completion.jpg`);
  }

  // Metrics against the baseline and the last round.
  const baseline = existsSync(`${UX}baseline.json`) ? JSON.parse(readFileSync(`${UX}baseline.json`, 'utf8')) : { scenarios: {} };
  const n = Number(ROUND.slice(2));
  const lastId = PHASE ? ROUND : `R-${String(n - 1).padStart(2, '0')}`;
  // The last measure before this one: this round's first measure for the after phase, else the last
  // round's measure after its change set (round-after.json) where it has one (T20 of R-04).
  const lastAfter = `${UX}rounds/${lastId}/round-after.json`;
  const lastFile = !PHASE && existsSync(lastAfter) ? lastAfter : `${UX}rounds/${lastId}/round.json`;
  const lastName = lastFile.slice(UX.length + 'rounds/'.length);
  const last = existsSync(lastFile) ? JSON.parse(readFileSync(lastFile, 'utf8')) : null;
  const metricRuns = gating.filter((r) => r.theme === adapter.metric_viewport_theme);
  const keys = Object.keys(metricRuns[0]?.metrics ?? {});
  const fs = findings();
  // The summed set and whether it changed since the last measure (T33 of R-06): a card made fixed or
  // dropped moves the trend's sums with no change in the app. A round.json before R-06 names no set;
  // the trend's last row gives its count then.
  const set = summed(adapter.scenarios, adapter.rotating);
  const lastSet: string[] | undefined = last?.summed;
  const lastRow = existsSync(`${UX}rounds/trend.md`)
    ? readFileSync(`${UX}rounds/trend.md`, 'utf8')
        .split('\n')
        .filter((l) => /^\| R-\d{2} /.test(l) && !l.startsWith(`| ${ROUND} `))
        .at(-1)
    : undefined;
  const lastCount = lastSet ? lastSet.length : lastRow ? Number(lastRow.split('|')[3].trim()) : NaN;
  const setNote = lastSet
    ? [...set.filter((s) => !lastSet.includes(s)).map((s) => `+ ${s}`), ...lastSet.filter((s) => !set.includes(s)).map((s) => `- ${s}`)].join(', ')
    : lastCount !== set.length && !Number.isNaN(lastCount)
      ? `${lastCount} to ${set.length} scenarios`
      : '';

  const lines: string[] = [];
  lines.push(`# ${ROUND} report${PHASE ? `, ${PHASE} the change set` : ''}`, '');
  lines.push(`Date ${date}. App at commit ${commit}${dirty}. Fixtures: ui/fixtures (synthetic). Written by ux/round.sh. Raw run files: \`${raw}/\`.`, '');
  if (changed.length) {
    const names = (ps: string[]) => (ps.length ? ps.map((p) => `\`${p}\``).join(', ') : 'none');
    lines.push(`- Uncommitted in the app (ui/app/src, without its unit tests): ${names(app)}.`);
    lines.push(`- Uncommitted in the fixtures (ui/fixtures): ${names(fixtures)}.`);
    lines.push(`- Uncommitted in the round's tools, cards and adapter: ${names(tools)}. A number that moved with no change in the app moved with these.`, '');
  }
  lines.push('## Scenarios', '');
  lines.push(`- Summed (${set.length}): ${set.join(', ')}. Rotating: ${(adapter.rotating ?? []).join(', ') || 'none'}.`);
  lines.push(setNote ? `- The summed set changed since ${lastName}: ${setNote}. The trend's sums and pass counts move with it, whatever the app does.` : `- The summed set is the one of ${lastName}.`, '');
  // T36 of R-06: a card's expectations, each with what checks it; a run is right only as far as these reach.
  const expectations = adapter.scenarios.flatMap((name) => card(name).expectations.map((e, i) => ({ name, e, check: CHECKS[name]?.[i] ?? 'none: not named' })));
  const cover = coverage(expectations.map((x) => x.check));
  lines.push('## Card expectations and what checks them', '');
  lines.push(`Of ${expectations.length} expectations, ${cover.full} are checked, ${cover.part} in part and ${cover.none} by nothing; a run is right only as far as these reach.`, '');
  lines.push('| scenario | expectation | checked by |', '|---|---|---|');
  for (const x of expectations) lines.push(`| ${x.name} | ${x.e} | ${x.check} |`);
  lines.push('');
  lines.push('## Levels', '');
  lines.push('- This report: L2 layout contract and axe-core at every moment, L3 screen-only user, on every scenario, viewport and theme.');
  lines.push('- Outside it: L1 unit tests and the gates run in `task check:app` (the keyboard half of gate 5 too); L7, the two review agents, write review-heuristics.md and review-report.md after this report.');
  lines.push('- Not run: L0 (the UI has no guidance cue), L4 and L5 (paid levels), L6 and L8 (people).');
  lines.push('- So: no survey, no recordings of people, no probe misses. Each run\'s recording is its screenshots and the bot\'s log in round.json and raw/.', '');
  lines.push('## Gates at the gating viewports', '');
  lines.push(`- ${gating.filter(completes).length} of ${gating.length} runs complete: the target in view and right.`);
  lines.push(`- ${gating.filter(clean).length} of ${gating.length} runs are clean: no layout or axe problem at any moment.`, '');
  const table = (rs: Run[]) => {
    lines.push('| scenario | viewport | theme | end glance | scrolls | right | distinct problems |', '|---|---|---|---|---|---|---|');
    for (const r of rs) {
      lines.push(`| ${r.scenario}${r.variant === 'B' ? ' on B' : ''} | ${vpName(r.viewport)} | ${r.theme} | ${r.completion.seen} | ${scrolls(r.log)} | ${r.completion.right ? 'yes' : 'no'} | ${distinct(r)} |`);
    }
  };
  lines.push('End glance is where the target was at the end (1 in view); scrolls are the scroll actions the bot needed on the way.', '');
  table(gating);
  lines.push('', '## Measured-only viewports (not gated)', '');
  lines.push(`- ${measured.filter(completes).length} of ${measured.length} runs complete.`);
  lines.push(`- ${measured.filter(clean).length} of ${measured.length} runs are clean.`, '');
  table(measured);
  lines.push('', '## Problems seen', '');
  listProblems(problems);
  lines.push('', `## Metrics, ${adapter.metric_viewport_theme} theme (lower is better)`, '');
  lines.push(
    `Each cell: the value; the baseline of \`ux/baseline.json\` with the difference and whether it is within the tolerance, beyond it, or better (to be taken into the baseline); the value of ${lastName} (marked ${lastId}) where it differs.`,
    '',
  );
  lines.push(`| scenario | ${keys.join(' | ')} |`, `|---|${keys.map(() => '---').join('|')}|`);
  for (const r of metricRuns) {
    const id = `${r.scenario}@${vpName(r.viewport)}`;
    const cells = keys.map((k) => cell(r.metrics[k], baseline.scenarios[id]?.[k] as Entry | undefined, last?.metrics?.[id]?.[k], lastId, (adapter.rotating ?? []).includes(r.scenario)));
    lines.push(`| ${id} | ${cells.join(' | ')} |`);
  }

  // What moved since the last measure (triage rule 4): every run and metric cell that changed.
  const nowSummary: RoundSummary = {
    runs: all.map((r) => ({ id: label({ ...r, viewport: vpName(r.viewport) }), complete: completes(r), clean: clean(r), scrolls: scrolls(r.log), problems: distinct(r) })),
    metrics: Object.fromEntries(metricRuns.map((r) => [`${r.scenario}@${vpName(r.viewport)}`, r.metrics])),
  };
  lines.push('', `## What moved since ${lastName}`, '');
  if (!last) lines.push(`no ${lastName}`);
  else {
    const m = moved(summary(last), nowSummary);
    lines.push(m.length ? m.map((l) => `- ${l}`).join('\n') : 'nothing');
  }

  // The open design decision: A and B side by side on B's scenarios.
  const d = adapter.decision;
  const decision: Record<string, Record<string, { A: number; B: number }>> = {};
  if (d && bruns.length) {
    lines.push('', `## Decision ${d.id}: A against B (${d.finding})`, '');
    lines.push(`B: ${d.b}; built behind the address parameter \`${d.param}\`. A is the default.`, '');
    const bg = bruns.filter((r) => r.gating);
    const bm = bruns.filter((r) => !r.gating);
    lines.push(`- B at the gating viewports: ${bg.filter(completes).length} of ${bg.length} runs complete, ${bg.filter(clean).length} of ${bg.length} clean.`);
    lines.push(`- B at the measured-only viewports: ${bm.filter(completes).length} of ${bm.length} complete, ${bm.filter(clean).length} of ${bm.length} clean.`, '');
    // Every viewport, the measured-only ones too, in the metric theme.
    const dr = (rs: Run[]) =>
      rs.filter((r) => r.theme === adapter.metric_viewport_theme).map((r) => ({ scenario: r.scenario, viewport: vpName(r.viewport), gating: r.gating, metrics: r.metrics }));
    const da = dr(runs.filter((r) => d.scenarios.includes(r.scenario)));
    const db = dr(bruns);
    for (const b of db) {
      const a = da.find((r) => r.scenario === b.scenario && r.viewport === b.viewport);
      if (a) decision[`${b.scenario}@${b.viewport}`] = Object.fromEntries(keys.map((k) => [k, { A: a.metrics[k], B: b.metrics[k] }]));
    }
    lines.push('| scenario | viewport | key | A | B | B against A |', '|---|---|---|---|---|---|');
    lines.push(...decisionRows(da, db, keys, (id, k) => (baseline.scenarios[id]?.[k] as Entry | undefined)?.tolerance ?? 0));
    lines.push('', 'Keys not listed are equal on A and B. Problems seen on B:', '');
    listProblems(problemsOf(bruns));
    lines.push('', 'B at the measured-only viewports:', '');
    table(bm);
    // Every gating viewport, not only the first: A and B may differ only at a smaller one (T24 of R-04).
    lines.push('', 'Frames after the session opens, every gating viewport, light theme:', '');
    for (const b of bg.filter((r) => r.theme === 'light')) {
      const a = runs.find((r) => r.scenario === b.scenario && vpName(r.viewport) === vpName(b.viewport) && r.theme === 'light');
      if (!a) continue;
      // The moment after the row was clicked: the session as it opens.
      const at = (r: Run) => r.moments.find((m) => m.label.startsWith('after the row')) ?? r.moments[r.moments.length - 1];
      lines.push(`- ${b.scenario} ${vpName(b.viewport)}: A ![](${copy(at(a).shot, `decision-a-${b.scenario}-${vpName(b.viewport)}.jpg`)}) B ![](${copy(at(b).shot, `decision-b-${b.scenario}-${vpName(b.viewport)}.jpg`)})`);
    }
  }

  lines.push('', '## Worst moments', '');
  if (!worst.length) lines.push('none');
  for (const w of worst) {
    lines.push(
      `- ${w.r.scenario}${w.r.variant === 'B' ? ' on B' : ''} ${vpName(w.r.viewport)} ${w.r.theme}, ${w.m.label}: ${w.m.problems.length} problem(s)${completes(w.r) ? '' : `, the run does not complete${w.r.completion.error ? ` (${w.r.completion.error})` : ''}`}${w.r.gating ? '' : ' (measured only)'}. ![](${w.shot})`,
    );
  }
  lines.push('', '## Completion frames', '');
  for (const c of completions) lines.push(`- ${c.r.scenario} ${first} ${c.r.theme}: ![](${c.shot})`);
  lines.push('', `Contact sheets, key moments at ${first}: ![light](${shots}/contact-light.jpg) ![dark](${shots}/contact-dark.jpg); completion frames at every viewport: ![light](${shots}/contact-light-completion.jpg) ![dark](${shots}/contact-dark-completion.jpg)`, '');
  lines.push('## Findings', '', 'As of this report; the review agents file theirs after it.', '');
  // found_on names the version a finding shows on (T25 of R-04): step 2 of the decision order counts it.
  lines.push(fs.length ? fs.map((f) => `- ${f.id} ${f.severity} ${f.status}, found on ${f.found_on || '?'}: ${f.title}`).join('\n') : 'none');
  lines.push('');
  writeFileSync(`${rdir}report${SUFFIX}.md`, lines.join('\n'));

  const metrics = nowSummary.metrics;
  writeFileSync(
    `${rdir}round${SUFFIX}.json`,
    `${JSON.stringify(
      {
        round: ROUND,
        phase: PHASE || 'first',
        date,
        commit: commit + (app.length ? '+dirty' : ''),
        summed: set,
        rotating: adapter.rotating ?? [],
        gating: { runs: gating.length, complete: gating.filter(completes).length, clean: gating.filter(clean).length, pass: gating.filter(ok).length },
        measured: { runs: measured.length, complete: measured.filter(completes).length, clean: measured.filter(clean).length, pass: measured.filter(ok).length },
        problems: Object.fromEntries([...problems.entries()].map(([p, e]) => [p, [...e.where].sort()])),
        metrics,
        ...(d ? { decision: { id: d.id, metrics: decision } } : {}),
        runs: all.map((r) => ({
          scenario: r.scenario,
          variant: r.variant,
          viewport: vpName(r.viewport),
          theme: r.theme,
          gating: r.gating,
          completion: r.completion,
          scrolls: scrolls(r.log),
          problems: r.moments.flatMap((m) => m.problems.map((p) => `${m.label}: ${p}`)),
          log: r.log,
        })),
      },
      null,
      2,
    )}\n`,
  );

  // trend.md: one row per round, the last measure of the round. The open counts of every row are
  // recomputed from the finding records (filed_in, closed_in) at the end of that row's round.
  const trend = `${UX}rounds/trend.md`;
  const rows = existsSync(trend) ? readFileSync(trend, 'utf8').split('\n').filter((l) => /^\| R-\d{2} /.test(l) && !l.startsWith(`| ${ROUND} `)) : [];
  // The sums and the pass counts leave out the rotating cards (T21 of R-04, T29 of R-05), so a row
  // compares with the one before it; the report counts every run.
  const sumRuns = metricRuns.filter((r) => set.includes(r.scenario));
  const sum = (k: string) => sumRuns.reduce((a, r) => a + (r.metrics[k] ?? 0), 0);
  rows.push(
    trendRow({
      round: ROUND,
      date,
      scenarios: set.length,
      gating: [gating.filter((r) => set.includes(r.scenario) && ok(r)).length, gating.filter((r) => set.includes(r.scenario)).length],
      measured: [measured.filter((r) => set.includes(r.scenario) && ok(r)).length, measured.filter((r) => set.includes(r.scenario)).length],
      problems: problemsOf(runs.filter((r) => set.includes(r.scenario))).size,
      actions: sum('screen_only.actions'),
      looks: sum('screen_only.looks'),
      reading: sum('reading_load.max'),
    }),
  );
  const withOpen = rows.sort().map((l) => {
    const cells = l.split('|');
    const o = openAt(fs, cells[1].trim());
    cells[cells.length - 2] = ` ${o.S1}/${o.S2}/${o.S3} `;
    return cells.join('|');
  });
  // A note under the table for each round whose summed set changed (T33 of R-06), kept across rewrites.
  const notes = existsSync(trend) ? readFileSync(trend, 'utf8').split('\n').filter((l) => /^- R-\d{2}: /.test(l) && !l.startsWith(`- ${ROUND}: `)) : [];
  if (setNote) notes.push(`- ${ROUND}: the summed set changed (${setNote}); the sums and pass counts are not comparable with the row before.`);
  writeFileSync(trend, TREND_HEAD + withOpen.join('\n') + '\n' + (notes.length ? `\n${notes.sort().join('\n')}\n` : ''));
});
