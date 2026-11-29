/**
 * Break points in the code of table cells (SUF-015): a `<wbr>` between the words of a name, so a
 * narrow column breaks `CompactionDidNotShrink` as `Compaction` `Did` `Not` `Shrink` and never
 * inside a word, and needs only the width of its longest word. The words of a name: a capital
 * after a small letter or a digit (`DidNot`), the last capital of a run before a small letter
 * (`HTTPServer`), and the place after `_`, `.`, `/`, `:` or `-` (`tokens_after`); a part of more
 * than 24 characters without a space (a digest) every 16 characters. The text of the code does
 * not change. Left as they are: code outside a table, code blocks, and the code of a link or of
 * the first cell of a row, which the site keeps whole with `white-space: nowrap` (Chrome
 * breaks at a `<wbr>` even there).
 */

interface Node {
  type: string;
  tagName?: string;
  value?: string;
  properties?: Record<string, unknown>;
  children?: Node[];
}

const BOUNDARY = /(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])|(?<=[_./:-])(?=[^_./:\-\s])/g;

/** The words of `text` between its break points, in order; one part when it has none. */
export function breakParts(text: string): string[] {
  // A part with no word in it, such as the hex of a digest, breaks every 16 characters.
  return text.split(BOUNDARY).flatMap((p) => (p.length > 24 && !/\s/.test(p) ? (p.match(/.{1,16}/g) ?? [p]) : [p]));
}

function withBreaks(code: Node): void {
  const out: Node[] = [];
  for (const child of code.children ?? []) {
    if (child.type !== 'text' || !child.value) {
      out.push(child);
      continue;
    }
    breakParts(child.value).forEach((part, i) => {
      if (i > 0) out.push({type: 'element', tagName: 'wbr', properties: {}, children: []});
      out.push({type: 'text', value: part});
    });
  }
  code.children = out;
}

const element = (n: Node, ...tags: string[]) => n.type === 'element' && tags.includes(n.tagName ?? '');

function visit(node: Node, inCell: boolean): void {
  if (element(node, 'pre', 'a')) return;
  if (element(node, 'code')) {
    if (inCell) withBreaks(node);
    return;
  }
  if (element(node, 'tr')) {
    const cells = (node.children ?? []).filter((c) => element(c, 'td', 'th'));
    for (const c of cells.slice(1)) visit(c, true);
    return;
  }
  for (const child of node.children ?? []) visit(child, inCell);
}

/** The rehype plugin, registered for the docs in docusaurus.config.ts. */
export default function rehypeCodeBreaks(): (tree: Node) => void {
  return (tree) => visit(tree, false);
}
