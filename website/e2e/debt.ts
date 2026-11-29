// The recorded debt of the docs-site gates: each test title (or, for the gates, a prefix of
// `<scenario> <viewport> <theme>`) that fails on the current site, with the finding of
// ux/site/findings that names its defect. Such a test is marked test.fail: the gate stays green
// and the debt stays visible; the test turns red the day the defect is gone, and the line goes
// with the fix. Empty from S-01's change set (SUF-001) to S-04, when the page gate took the whole
// layout contract (S-03, T5) and met two boxes that scroll sideways at the gating widths.

export const EXPECTED_FAIL: Record<string, string> = {
  'page /docs/catalog': 'SUF-020 open: the table of the architectures as a whole scrolls sideways in its box',
  'page /docs/blocks/9-composition/deployment': 'SUF-020 open: the lifecycle of a deployment scrolls sideways in its box',
};

export function expectedFail(title: string): string | undefined {
  return Object.entries(EXPECTED_FAIL).find(([k]) => title === k || title.startsWith(`${k} `))?.[1];
}
