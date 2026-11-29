/**
 * The name of its column on every body cell of a Markdown table, as `data-label` (S-06 decision on
 * SUF-026, version B): below 997 px, with the flag of src/tablesFlag.ts on, a table row is drawn as
 * one block, each cell under the name of its column (blocks.css). Without the flag the attribute
 * draws nothing. The name is the text of the header cell of the same column.
 */

interface Node {
  type: string;
  tagName?: string;
  value?: string;
  properties?: Record<string, unknown>;
  children?: Node[];
}

const element = (n: Node, ...tags: string[]) => n.type === 'element' && tags.includes(n.tagName ?? '');

function textOf(n: Node): string {
  if (n.type === 'text') return n.value ?? '';
  return (n.children ?? []).map(textOf).join('');
}

function rows(n: Node, out: Node[] = []): Node[] {
  for (const c of n.children ?? []) {
    if (element(c, 'tr')) out.push(c);
    else if (element(c, 'thead', 'tbody', 'tfoot')) rows(c, out);
  }
  return out;
}

function label(table: Node): void {
  const all = rows(table);
  const head = all.find((r) => (r.children ?? []).some((c) => element(c, 'th')));
  if (!head) return;
  const names = (head.children ?? []).filter((c) => element(c, 'th')).map((c) => textOf(c).replace(/\s+/g, ' ').trim());
  for (const r of all) {
    if (r === head) continue;
    (r.children ?? [])
      .filter((c) => element(c, 'td'))
      .forEach((c, i) => {
        if (names[i]) c.properties = {...(c.properties ?? {}), dataLabel: names[i]};
      });
  }
}

function visit(node: Node): void {
  if (element(node, 'table')) {
    label(node);
    return;
  }
  for (const child of node.children ?? []) visit(child);
}

/** The rehype plugin, registered for the docs in docusaurus.config.ts. */
export default function rehypeCellLabels(): (tree: Node) => void {
  return (tree) => visit(tree);
}
