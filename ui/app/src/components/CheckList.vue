<script setup lang="ts">
import { computed } from 'vue';
import type { SessionChecksRow } from '../generated/types.ts';
import { verdictStatus } from '../legend.ts';
import { int, plural } from '../format.ts';

const props = defineProps<{ checks: SessionChecksRow[] }>();

const order = { Gap: 0, Unk: 1, Ok: 2 } as const;
const sorted = computed(() => props.checks.slice().sort((a, b) => order[a.verdict] - order[b.verdict] || a.check.localeCompare(b.check)));

// The line under a check is the catalogue's statement of what the check looks for: beside "Found" it
// says what happened; beside "Passed" it would read as if it had happened too, so there it is said as
// what the check looks for (UXF-033).
// The verdict in words and what the check counted: matches, the possible ones (those resting on a
// fact that is not certain) said apart.
function status(c: SessionChecksRow): string {
  const verdict = verdictStatus(c.verdict, c.severity).text;
  if (c.verdict === 'Ok') return verdict;
  const definite = c.rows - c.possible;
  if (definite <= 0) return `${verdict} · ${plural(c.possible, 'possible match', 'possible matches')}`;
  const sure = plural(definite, 'match', 'matches');
  return c.possible ? `${verdict} · ${sure}, ${int(c.possible)} possible` : `${verdict} · ${sure}`;
}

function title(check: string): string {
  const s = check.replace(/-/g, ' ');
  return s.charAt(0).toUpperCase() + s.slice(1);
}
</script>

<template>
  <ul class="checks">
    <li v-for="c in sorted" :key="c.check_id">
      <span class="badge" :style="{ background: verdictStatus(c.verdict, c.severity).color }" aria-hidden="true">
        {{ verdictStatus(c.verdict, c.severity).mark }}
      </span>
      <div class="body">
        <div class="head">
          <span class="name">{{ title(c.check) }}</span>
          <span class="status secondary">{{ status(c) }}</span>
        </div>
        <div class="about muted">{{ c.verdict === 'Ok' ? `Looks for: ${c.about}` : c.about }}</div>
      </div>
    </li>
    <li v-if="!checks.length" class="muted none">No check verdicts yet; they follow the session within 30 s.</li>
  </ul>
</template>

<style scoped>
.checks {
  list-style: none;
  margin: 0;
  padding: 0;
}
li {
  display: flex;
  gap: 12px;
  padding: 11px 0;
  border-bottom: 1px solid var(--grid);
}
li:last-child {
  border-bottom: 0;
}
.badge {
  flex: none;
  width: 20px;
  height: 20px;
  border-radius: 50%;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 11px;
  font-weight: 700;
  color: #fff;
  margin-top: 1px;
}
.body {
  min-width: 0;
  flex: 1;
}
.head {
  display: flex;
  justify-content: space-between;
  gap: 12px;
}
.name {
  font-weight: 500;
}
.about {
  font-size: 12.5px;
  margin-top: 2px;
}
.none {
  display: block;
  font-size: 13px;
}
</style>
