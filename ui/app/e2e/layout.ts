// The layout contract (L2) and the accessibility gate, checked at every state of a scenario:
// no horizontal page scroll and no element running past the viewport or scrolling sideways in
// its box; no text of an svg running past the svg; no text cut off without its full value in a
// title; the always-visible elements of the page 100 % in view and not covered; 0 serious or
// critical axe-core violations.

import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { where } from './bot.ts';
import { adapter, pageKind } from './scenarios.ts';

export async function contract(page: Page): Promise<string[]> {
  const found = await page.evaluate(() => {
    const out: string[] = [];
    const vw = document.documentElement.clientWidth;
    const name = (el: Element) => {
      const id = el.id ? `#${el.id}` : '';
      const c = el.getAttribute('class') ?? '';
      const cls = c.trim() ? `.${c.trim().split(/\s+/).join('.')}` : '';
      return `${el.tagName.toLowerCase()}${id}${cls}`;
    };
    if (document.documentElement.scrollWidth > vw + 1) out.push(`page scrolls sideways: ${document.documentElement.scrollWidth} > ${vw}`);
    const clipped = (el: Element) => {
      for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) {
        const s = getComputedStyle(p);
        if (s.overflowX !== 'visible') return true;
      }
      return false;
    };
    // Two texts of one svg printed over each other (UXF-027 of R-05): neither can be read. Boxes
    // that share more than 1 px across and down count; a text inside a hidden group does not. Down,
    // a text reaches from its box's bottom one font size up, not over its leading (T27 of R-05), so
    // two lines of a label set one under the other do not count.
    for (const svg of Array.from(document.body.querySelectorAll('svg'))) {
      const texts = Array.from(svg.querySelectorAll('text'))
        .map((t) => {
          const b = t.getBoundingClientRect();
          return { t, r: { left: b.left, right: b.right, width: b.width, bottom: b.bottom, top: b.bottom - parseFloat(getComputedStyle(t).fontSize) } };
        })
        .filter(({ t, r }) => r.width > 0 && (t.textContent ?? '').trim() !== '' && getComputedStyle(t).visibility !== 'hidden');
      for (let i = 0; i < texts.length; i++) {
        for (let j = i + 1; j < texts.length; j++) {
          const a = texts[i].r;
          const b = texts[j].r;
          const across = Math.min(a.right, b.right) - Math.max(a.left, b.left);
          const down = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
          if (across > 1 && down > 1) {
            const say = (t: Element) => `"${(t.textContent ?? '').trim().slice(0, 30)}"`;
            out.push(`svg texts print over each other: ${say(texts[i].t)} and ${say(texts[j].t)} (${Math.round(across)} px)`);
          }
        }
      }
    }
    for (const el of Array.from(document.body.querySelectorAll('*'))) {
      const svg = el.closest('svg');
      if (svg && el.tagName.toLowerCase() !== 'svg') {
        // Text drawn in an svg is held to the svg's box: past it, it is cut off or runs over the card.
        if (el.tagName.toLowerCase() !== 'text') continue;
        const t = el.getBoundingClientRect();
        const b = svg.getBoundingClientRect();
        if (t.width && (t.right > b.right + 1 || t.left < b.left - 1)) {
          out.push(`svg text runs past its svg: ${name(el)} "${(el.textContent ?? '').trim().slice(0, 40)}" (${Math.round(t.left)}..${Math.round(t.right)} of ${Math.round(b.left)}..${Math.round(b.right)})`);
        }
        // Down and up too (T5 of R-01, its vertical half): text above or below the svg is cut off as well.
        // The line box holds leading above the glyphs (T27 of R-05): the top that counts is one font
        // size above the box's bottom, where the tallest glyph can reach.
        const top = t.bottom - parseFloat(getComputedStyle(el).fontSize);
        if (t.height && (t.bottom > b.bottom + 1 || top < b.top - 1)) {
          out.push(`svg text runs past its svg vertically: ${name(el)} "${(el.textContent ?? '').trim().slice(0, 40)}" (y ${Math.round(top)}..${Math.round(t.bottom)} of ${Math.round(b.top)}..${Math.round(b.bottom)})`);
        }
        continue;
      }
      const s = getComputedStyle(el);
      if (s.display === 'none' || s.visibility === 'hidden') continue;
      const r = el.getBoundingClientRect();
      if (r.width === 0 || r.height === 0) continue;
      if ((r.right > vw + 1 || r.left < -1) && !clipped(el)) out.push(`runs past the viewport: ${name(el)} (${Math.round(r.left)}..${Math.round(r.right)} of ${vw})`);
      const he = el as HTMLElement;
      if ((s.overflowX === 'auto' || s.overflowX === 'scroll') && he.scrollWidth > he.clientWidth + 1) {
        out.push(`scrolls sideways in its box: ${name(el)} (${he.scrollWidth} > ${he.clientWidth})`);
      }
      if (s.textOverflow === 'ellipsis' && he.scrollWidth > he.clientWidth + 1) {
        const full = he.textContent?.trim() ?? '';
        const title = he.getAttribute('title') ?? he.closest('[title]')?.getAttribute('title') ?? '';
        if (!title || !title.includes(full.replace(/…$/, ''))) out.push(`text cut off without its full value: ${name(el)} "${full.slice(0, 40)}"`);
      }
    }
    return out;
  });
  const kind = pageKind(new URL(page.url()).pathname);
  for (const a of adapter.always_visible) {
    if (!a.pages.includes(kind)) continue;
    const l = a.name ? page.getByRole(a.role, { name: a.name }) : page.getByRole(a.role);
    const g = await where(l);
    if (g !== 1) found.push(`${a.id} is not fully in view and uncovered (glance ${g})`);
  }
  return [...new Set(found)];
}

export async function axe(page: Page): Promise<string[]> {
  const r = await new AxeBuilder({ page }).withTags(adapter.axe_tags).analyze();
  return r.violations
    .filter((v) => v.impact === 'serious' || v.impact === 'critical')
    .map((v) => `axe ${v.impact} ${v.id}: ${v.nodes.length} node(s), ${v.nodes.slice(0, 3).map((n) => n.target.join(' ')).join(', ')}`);
}
