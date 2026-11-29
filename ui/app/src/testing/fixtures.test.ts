// The fixtures' search names hold what the store indexes (crates/agenticspec-records/src/store.rs,
// the session row's `names`): the project, the title, then the session's own models and tools in
// the order they first appear, in lower case (T35 of R-06: every session carried the same tail).

import { describe, expect, it } from 'vitest';
import sessionScript from '../../../fixtures/scripts/sessions.json' with { type: 'json' };
import eventScript from '../../../fixtures/scripts/session_events.json' with { type: 'json' };
import { answer, fixtures } from './fixtures.ts';

function names(sessionId: string, project: string, title: string): string {
  const evs = fixtures.events.filter((e) => e.session_id === sessionId).sort((a, b) => a.ord - b.ord);
  const models: string[] = [];
  const tools: string[] = [];
  for (const e of evs) {
    if (e.kind === 'model_turn' && !models.includes(e.label)) models.push(e.label);
    if (e.kind === 'tool_call' && !tools.includes(e.label)) tools.push(e.label);
  }
  return [project, title, ...models, ...tools].join(' ').toLowerCase();
}

interface Payload {
  session_id: string;
  project: string;
  title: string;
  names: string;
}

describe('the search names of the fixtures', () => {
  it('are each session\'s project, title, models and tools', () => {
    for (const r of fixtures.sessions) expect(r.names, r.session_id).toBe(names(r.session_id, r.project, r.title ?? ''));
  });

  it('are the same in the channel scripts', () => {
    const steps = [...sessionScript.events, ...eventScript.events] as unknown as { event: string; payload: Payload }[];
    const rows = steps.filter((s) => s.event === 'agenticspec.view.SessionUpdated').map((s) => s.payload);
    expect(rows.length).toBeGreaterThan(0);
    for (const p of rows) expect(p.names, p.session_id).toBe(names(p.session_id, p.project, p.title));
  });

  it('find a session by its model and not by a tool it never called', () => {
    const titles = (q: string) => (answer(`/view/views/session-list?search=${q}`).rows as { title: string }[]).map((r) => r.title);
    expect(titles('model-demo-small')).toEqual(['Read the logs']);
    expect(titles('bash')).toEqual(['Port the store']);
  });
});
