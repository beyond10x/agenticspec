import {useId, useRef, type ReactNode} from 'react';
import {useScrollRegion} from './scrollRegion';

interface Transition {
  name: string;
  from: string[];
  to: string;
}

interface Props {
  entity: string;
  initial: string;
  states: string[];
  terminal?: string[] | null;
  transitions: Transition[];
}

interface Edge {
  from: string;
  to: string;
  label: string;
}

interface Pos {
  x: number;
  y: number;
  w: number;
}

/** A laid-out diagram: its size, where each state sits, its arrows and their labels. */
interface Drawing {
  width: number;
  height: number;
  pos: Map<string, Pos>;
  start: string;
  edges: {d: string; lx: number; ly: number; anchor: 'start' | 'middle' | 'end'; label: string}[];
}

// The names at the 14 px of key data (SUF-030): states 600 14px, transitions 14px, monospace.
const NODE_H = 30;
const ROW_H = 56;
const CHAR = 8.65;
const LABEL_CHAR = 8.55;
/** The top-to-bottom layout: the space between two states. */
const STEP_GAP = 24;
/** The padding and border of the frame around the diagram, both sides (blocks.css .as-life__frame). */
const FRAME_X = 26;

function nodeWidth(name: string): number {
  return Math.max(70, Math.round(name.length * CHAR + 26));
}

const labelWidth = (label: string) => Math.round(label.length * LABEL_CHAR);

/**
 * States in columns by their distance from the initial state, transitions as labelled arrows; arrows
 * that go back or skip a column arc around.
 */
function horizontal(initial: string, edges: Edge[], depth: Map<string, number>, columns: string[][]): Drawing {
  const rows = Math.max(1, ...columns.map((c) => c.length));
  const gapAfter = (d: number) => {
    const labels = edges.filter((e) => depth.get(e.from) === d && depth.get(e.to) === d + 1).map((e) => e.label.length);
    return Math.max(64, Math.round(Math.max(0, ...labels) * LABEL_CHAR + 30));
  };
  const hasSelf = edges.some((e) => e.from === e.to);
  const isBack = (e: Edge) => e.from !== e.to && (depth.get(e.to) ?? 0) < (depth.get(e.from) ?? 0);
  // A backward arrow from the top state of its column arcs over the diagram, any other under it.
  const backAbove = (e: Edge) => (columns[depth.get(e.from) ?? 0] ?? []).indexOf(e.from) === 0;
  const hasAbove =
    hasSelf ||
    edges.some((e) => (depth.get(e.to) ?? 0) - (depth.get(e.from) ?? 0) > 1 || (isBack(e) && backAbove(e)));
  const hasBelow = edges.some((e) => isBack(e) && !backAbove(e));
  const hasSide = edges.some((e) => e.from !== e.to && depth.get(e.to) === depth.get(e.from));
  const top = hasAbove ? 34 : 10;
  const left = 30;

  const pos = new Map<string, Pos>();
  let x = left;
  columns.forEach((col, d) => {
    const w = Math.max(...col.map(nodeWidth));
    col.forEach((s, i) => {
      const y = top + ((rows - col.length) * ROW_H) / 2 + i * ROW_H;
      const sw = nodeWidth(s);
      pos.set(s, {x: x + (w - sw) / 2, y, w: sw});
    });
    x += w + (d < columns.length - 1 ? gapAfter(d) : 0);
  });
  const contentBottom = top + (rows - 1) * ROW_H + NODE_H;
  const out: Drawing['edges'] = [];
  for (const e of edges) {
    const a = pos.get(e.from);
    const b = pos.get(e.to);
    if (!a || !b) continue;
    const da = depth.get(e.from) ?? 0;
    const db = depth.get(e.to) ?? 0;
    let d: string;
    let lx: number;
    let ly: number;
    let anchor: 'start' | 'middle' | 'end' = 'middle';
    if (e.from === e.to) {
      const x1 = a.x + a.w * 0.3;
      const x2 = a.x + a.w * 0.7;
      d = `M${x1} ${a.y} C${x1 - 6} ${a.y - 30} ${x2 + 6} ${a.y - 30} ${x2} ${a.y}`;
      lx = a.x + a.w / 2;
      ly = a.y - 26;
    } else if (db - da === 1) {
      const sx = a.x + a.w;
      const sy = a.y + NODE_H / 2;
      const tx = b.x;
      const ty = b.y + NODE_H / 2;
      const m = (tx - sx) / 2;
      d = `M${sx} ${sy} C${sx + m} ${sy} ${tx - m} ${ty} ${tx} ${ty}`;
      // The label sits right-aligned over the arrow's arrival, where arrows that fan out of one
      // state are a row apart; the column gap is wide enough for the longest label.
      lx = tx - 10;
      ly = ty - 6;
      anchor = 'end';
    } else if (db > da || (db < da && backAbove(e))) {
      const sx = a.x + a.w / 2;
      const tx = b.x + b.w / 2;
      const c = Math.min(a.y, b.y) - 30;
      d = `M${sx} ${a.y} C${sx} ${c} ${tx} ${c} ${tx} ${b.y}`;
      lx = (sx + tx) / 2;
      ly = 0.25 * Math.min(a.y, b.y) + 0.75 * c - 4;
    } else if (db < da) {
      const sx = a.x + a.w / 2;
      const tx = b.x + b.w / 2;
      const c = Math.max(a.y, b.y) + NODE_H + 30;
      d = `M${sx} ${a.y + NODE_H} C${sx} ${c} ${tx} ${c} ${tx} ${b.y + NODE_H}`;
      lx = (sx + tx) / 2;
      ly = 0.25 * (Math.max(a.y, b.y) + NODE_H) + 0.75 * c + 12;
    } else {
      const sx = a.x + a.w;
      const c = Math.max(a.x + a.w, b.x + b.w) + 34;
      d = `M${sx} ${a.y + NODE_H / 2} C${c} ${a.y + NODE_H / 2} ${c} ${b.y + NODE_H / 2} ${b.x + b.w} ${b.y + NODE_H / 2}`;
      lx = c - 4;
      ly = (a.y + b.y) / 2 + NODE_H / 2 + 4;
    }
    out.push({d, lx, ly, anchor, label: e.label});
  }
  return {width: x + (hasSide ? 52 : 16), height: contentBottom + (hasBelow ? 40 : 10), pos, start: initial, edges: out};
}
/**
 * The same diagram top to bottom, for a box narrower than the diagram above (SUF-020): one state per
 * row, in the order of their distance from the initial state; an arrow to the next row goes straight
 * down, an arrow further down arcs on the right and an arrow back up arcs on the left, a longer arc
 * outside a shorter one, so no arrow passes behind a state. Arcs back to one state with one name
 * carry their label once.
 */
function vertical(initial: string, edges: Edge[], depth: Map<string, number>, columns: string[][]): Drawing {
  const order = columns.flat();
  const row = new Map(order.map((s, i) => [s, i]));
  const at = (s: string) => row.get(s) ?? 0;
  const w = Math.max(...order.map(nodeWidth));
  const pitch = NODE_H + STEP_GAP;
  const top = 22;

  // A level per arc on each side: an arc sits outside every shorter arc whose rows it overlaps.
  const sideOf = (e: Edge) => (e.from === e.to ? 'self' : at(e.to) === at(e.from) + 1 ? 'next' : at(e.to) > at(e.from) ? 'right' : 'left');
  const level = new Map<Edge, number>();
  for (const side of ['left', 'right'] as const) {
    const arcs = edges.filter((e) => sideOf(e) === side).sort((a, b) => Math.abs(at(a.to) - at(a.from)) - Math.abs(at(b.to) - at(b.from)));
    for (const e of arcs) {
      const [lo, hi] = [Math.min(at(e.from), at(e.to)), Math.max(at(e.from), at(e.to))];
      let l = 0;
      for (const [o, ol] of level) {
        if (sideOf(o) !== side) continue;
        const [olo, ohi] = [Math.min(at(o.from), at(o.to)), Math.max(at(o.from), at(o.to))];
        if (olo < hi && ohi > lo) l = Math.max(l, ol + 1);
      }
      level.set(e, l);
    }
  }
  const reach = (e: Edge) => 16 + 10 * (level.get(e) ?? 0);
  // One label for the arcs of a side that go to one state under one name: on the shortest of them.
  const labelled = new Set<Edge>();
  const seen = new Set<string>();
  for (const e of [...edges].sort((a, b) => (level.get(a) ?? 0) - (level.get(b) ?? 0))) {
    const key = `${sideOf(e)}\u0000${e.to}\u0000${e.label}`;
    if (sideOf(e) === 'next' || sideOf(e) === 'self' || !seen.has(key)) labelled.add(e);
    seen.add(key);
  }
  const lane = (side: 'left' | 'right') => {
    const arcs = edges.filter((e) => sideOf(e) === side || (side === 'right' && sideOf(e) === 'self'));
    if (!arcs.length) return 8;
    return Math.max(...arcs.map((e) => (sideOf(e) === 'self' ? 30 : reach(e)) + (labelled.has(e) ? labelWidth(e.label) + 6 : 0))) + 8;
  };
  const leftW = lane('left');
  const rightW = Math.max(lane('right'), ...edges.filter((e) => sideOf(e) === 'next').map((e) => labelWidth(e.label) + 14 - w / 2));
  const x0 = leftW;
  const pos = new Map<string, Pos>();
  order.forEach((s, i) => {
    const sw = nodeWidth(s);
    pos.set(s, {x: x0 + (w - sw) / 2, y: top + i * pitch, w: sw});
  });

  const placed: {x1: number; x2: number; y: number}[] = [];
  const place = (lx: number, ly: number, anchor: 'start' | 'end', label: string) => {
    const lw = labelWidth(label);
    const x1 = anchor === 'start' ? lx : lx - lw;
    let y = ly;
    for (let i = 0; i < 4 && placed.some((p) => Math.abs(p.y - y) < 15 && x1 < p.x2 + 4 && x1 + lw > p.x1 - 4); i++) y += 16;
    placed.push({x1, x2: x1 + lw, y});
    return y;
  };

  const out: Drawing['edges'] = [];
  for (const e of edges) {
    const a = pos.get(e.from);
    const b = pos.get(e.to);
    if (!a || !b) continue;
    const side = sideOf(e);
    const midA = a.y + NODE_H / 2;
    const midB = b.y + NODE_H / 2;
    const show = labelled.has(e) ? e.label : '';
    if (side === 'self') {
      const sx = a.x + a.w;
      out.push({d: `M${sx} ${a.y + 6} C${sx + 26} ${a.y - 4} ${sx + 26} ${a.y + NODE_H + 4} ${sx} ${a.y + NODE_H - 6}`, lx: sx + 24, ly: place(sx + 24, midA + 4, 'start', show), anchor: 'start', label: show});
    } else if (side === 'next') {
      const cx = a.x + a.w / 2;
      const lx = cx + 6;
      out.push({d: `M${cx} ${a.y + NODE_H} L${cx} ${b.y}`, lx, ly: place(lx, (a.y + NODE_H + b.y) / 2 + 4, 'start', show), anchor: 'start', label: show});
    } else if (side === 'right') {
      const sx = a.x + a.w;
      const tx = b.x + b.w;
      const edge = x0 + w;
      const xr = edge + reach(e);
      const c = (xr - (sx + tx) / 8) / 0.75;
      const lx = xr + 4;
      out.push({d: `M${sx} ${midA} C${c} ${midA} ${c} ${midB} ${tx} ${midB}`, lx, ly: place(lx, (midA + midB) / 2 + 4, 'start', show), anchor: 'start', label: show});
    } else {
      const sx = a.x;
      const tx = b.x;
      const xl = x0 - reach(e);
      const c = (xl - (sx + tx) / 8) / 0.75;
      const lx = xl - 4;
      out.push({d: `M${sx} ${midA} C${c} ${midA} ${c} ${midB} ${tx} ${midB}`, lx, ly: place(lx, (midA + midB) / 2 + 4, 'end', show), anchor: 'end', label: show});
    }
  }
  void depth;
  return {width: Math.ceil(x0 + w + rightW), height: top + order.length * pitch - STEP_GAP + 10, pos, start: initial, edges: out};
}

function Diagram({drawing, vertical: down, states, terminal, initial, description, uid, className}: {
  drawing: Drawing;
  vertical: boolean;
  states: string[];
  terminal: string[];
  initial: string;
  description: string;
  uid: string;
  className: string;
}): ReactNode {
  const {width, height, pos} = drawing;
  const init = pos.get(initial);
  return (
    <svg className={className} width={width} height={height} viewBox={`0 0 ${width} ${height}`} role="img" aria-label={description}>
      <defs>
        <marker id={`${uid}-a`} viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
          <path className="as-life__arrow" d="M0 0L10 5L0 10z" />
        </marker>
      </defs>
      {init && !down && (
        <g>
          <circle className="as-life__start" cx={8} cy={init.y + NODE_H / 2} r={4} />
          <path className="as-life__edge" d={`M12 ${init.y + NODE_H / 2} L${init.x} ${init.y + NODE_H / 2}`} markerEnd={`url(#${uid}-a)`} />
        </g>
      )}
      {init && down && (
        <g>
          <circle className="as-life__start" cx={init.x + init.w / 2} cy={6} r={4} />
          <path className="as-life__edge" d={`M${init.x + init.w / 2} 10 L${init.x + init.w / 2} ${init.y}`} markerEnd={`url(#${uid}-a)`} />
        </g>
      )}
      {drawing.edges.map((e, i) => (
        <path key={`p${i}`} className="as-life__edge" d={e.d} markerEnd={`url(#${uid}-a)`} />
      ))}
      {states.map((s) => {
        const p = pos.get(s);
        if (!p) return null;
        const term = terminal.includes(s);
        return (
          <g key={s} className={`as-life__node${term ? ' as-life__node--terminal' : ''}${s === initial ? ' as-life__node--initial' : ''}`}>
            {term && <rect className="outer" x={p.x - 3} y={p.y - 3} width={p.w + 6} height={NODE_H + 6} rx={17} />}
            <rect x={p.x} y={p.y} width={p.w} height={NODE_H} rx={14} />
            <text x={p.x + p.w / 2} y={p.y + NODE_H / 2 + 5} textAnchor="middle">
              {s}
            </text>
          </g>
        );
      })}
      {drawing.edges.map((e, i) => (
        <text key={`l${i}`} className="as-life__label" x={e.lx} y={e.ly} textAnchor={e.anchor}>
          {e.label}
        </text>
      ))}
    </svg>
  );
}

/**
 * An entity's lifecycle as a small state diagram: states in columns by their distance from the
 * initial state, transitions as labelled arrows. In a box narrower than that, the same diagram runs
 * top to bottom (SUF-020), chosen by a container query of the figure, so the page loads in its final
 * layout and needs no script.
 */
export default function Lifecycle({entity, initial, states, terminal: terminalProp, transitions}: Props): ReactNode {
  const terminal = terminalProp ?? [];
  const frame = useRef<HTMLDivElement>(null);
  const region = useScrollRegion(frame, `Lifecycle of ${entity}`);
  const uid = useId().replace(/[^a-zA-Z0-9_-]/g, '');
  const merged = new Map<string, Edge>();
  for (const t of transitions) {
    for (const f of t.from) {
      const key = `${f}\u0000${t.to}`;
      const e = merged.get(key);
      if (e) {
        if (!e.label.split(', ').includes(t.name)) e.label += `, ${t.name}`;
      } else merged.set(key, {from: f, to: t.to, label: t.name});
    }
  }
  const edges = [...merged.values()];

  // Columns by breadth-first distance from the initial state.
  const depth = new Map<string, number>([[initial, 0]]);
  const order: string[] = [initial];
  for (let i = 0; i < order.length; i++) {
    const s = order[i];
    for (const e of edges) {
      if (e.from === s && !depth.has(e.to)) {
        depth.set(e.to, (depth.get(s) ?? 0) + 1);
        order.push(e.to);
      }
    }
  }
  const last = Math.max(0, ...depth.values());
  for (const s of states) {
    if (!depth.has(s)) {
      depth.set(s, last + 1);
      order.push(s);
    }
  }
  const columns: string[][] = [];
  for (const s of order) {
    const d = depth.get(s) ?? 0;
    (columns[d] ??= []).push(s);
  }

  const across = horizontal(initial, edges, depth, columns);
  const down = vertical(initial, edges, depth, columns);
  // The top-to-bottom diagram only where it is the narrower one.
  const turns = down.width < across.width;
  const description = `Lifecycle of ${entity}: starts ${initial}; ${edges
    .map((e) => `${e.label} moves ${e.from} to ${e.to}`)
    .join('; ')}${terminal.length ? `; ends in ${terminal.join(', ')}` : ''}.`;
  const common = {states, terminal, initial, description, uid};
  return (
    <figure className={`as-life${turns ? ` as-life--${uid}` : ''}`}>
      {/* As inner HTML: the build minifies the CSS of the page, and React does not compare inner HTML when it hydrates. */}
      {turns && (
        <style
          dangerouslySetInnerHTML={{
            __html: `@container (max-width: ${Math.ceil(across.width + FRAME_X)}px) { .as-life.as-life--${uid} svg.as-life__across { display: none; } .as-life.as-life--${uid} svg.as-life__down { display: block; } }`,
          }}
        />
      )}
      <div className="as-life__frame" ref={frame} {...region}>
        <p className="as-life__title">Lifecycle of {entity}</p>
        <Diagram drawing={across} vertical={false} className="as-life__across" {...common} />
        {turns && <Diagram drawing={down} vertical className="as-life__down" {...common} uid={`${uid}-d`} />}
      </div>
      {terminal.length > 0 && (
        <figcaption className="as-life__ends">
          Ends in {terminal.map((s, i) => (
            <span key={s}>
              {i > 0 && ', '}
              <code>{s}</code>
            </span>
          ))}
          .
        </figcaption>
      )}
    </figure>
  );
}
