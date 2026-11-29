// The pages of ui/agenticspec.ui.yaml as paths. `agenticspec serve` answers index.html for every
// path that is no file, so the paths are real URLs a host can open in a frame.

import { ref } from 'vue';

export type Route =
  | { page: 'overview'; query?: string }
  | { page: 'session'; sessionId: string }
  | { page: 'embed.session'; sessionId: string }
  | { page: 'embed.timeline'; sessionId: string }
  | { page: 'embed.events'; sessionId: string };

export function parse(path: string): Route {
  const parts = path.split('/').filter(Boolean).map(decodeURIComponent);
  if (parts[0] === 'session' && parts[1]) return { page: 'session', sessionId: parts[1] };
  if (parts[0] === 'embed' && parts[2]) {
    if (parts[1] === 'session') return { page: 'embed.session', sessionId: parts[2] };
    if (parts[1] === 'timeline') return { page: 'embed.timeline', sessionId: parts[2] };
    if (parts[1] === 'events') return { page: 'embed.events', sessionId: parts[2] };
  }
  return { page: 'overview' };
}

export function href(route: Route): string {
  switch (route.page) {
    case 'overview':
      return route.query ? `/?${route.query}` : '/';
    case 'session':
      return `/session/${encodeURIComponent(route.sessionId)}`;
    case 'embed.session':
      return `/embed/session/${encodeURIComponent(route.sessionId)}`;
    case 'embed.timeline':
      return `/embed/timeline/${encodeURIComponent(route.sessionId)}`;
    case 'embed.events':
      return `/embed/events/${encodeURIComponent(route.sessionId)}`;
  }
}

/**
 * Version B of design decision R-03-D1 (ux/rounds/R-04/decision.md), opened with ?layout=b and kept
 * for the life of the page: on a session with a found check, the Agents and Checks row stands above
 * the timeline. A is the default.
 */
export const layoutB = typeof location !== 'undefined' && new URLSearchParams(location.search).get('layout') === 'b';

export const route = ref<Route>(typeof location === 'undefined' ? { page: 'overview' } : parse(location.pathname));

// The list's search and slice, as the overview left them in its address when a session was opened.
let listQuery = '';

// The session the list was left for, so that back on the list the keyboard goes on from its row (UXF-022).
let left: string | null = null;

/** The session the list was left for, once: the list focuses its row when it comes back. */
export function takeReturn(): string | null {
  const id = left;
  left = null;
  return id;
}

/** The way back to the list, with the search and the slice it had. */
export function backToList(): Route {
  return { page: 'overview', query: listQuery || undefined };
}

export function go(to: Route): void {
  if (route.value.page === 'overview' && to.page === 'session') listQuery = location.search.replace(/^\?/, '');
  left = route.value.page === 'session' && to.page === 'overview' ? route.value.sessionId : null;
  const url = href(to);
  if (location.pathname !== url) history.pushState(null, '', url);
  route.value = to;
  window.scrollTo({ top: 0 });
}

if (typeof window !== 'undefined') {
  window.addEventListener('popstate', () => {
    const to = parse(location.pathname);
    left = route.value.page === 'session' && to.page === 'overview' ? route.value.sessionId : null;
    route.value = to;
  });
}
