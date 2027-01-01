// Highlights in the reader, kept in calibre's own form so calibre's viewer and Pandora share them.
//
// calibre stores where a highlight is as two CFIs inside its chapter (start_cfi and end_cfi, each
// starting at the document with /2 for <html>) plus the chapter's place in the spine (spine_index)
// and its file (spine_name). foliate, which draws them, wants one range CFI for the whole book.
// The helpers here turn one into the other.

import * as CFI from './foliate/epubcfi.js';
import { Overlayer } from './foliate/overlayer.js';

// calibre's own highlight colours (calibre/constants.py), for light and dark pages.
export const COLORS = {
  yellow: { light: '#ffeb6b', dark: '#906e00', name: 'Yellow' },
  green: { light: '#c0ed72', dark: '#306f50', name: 'Green' },
  blue: { light: '#add8ff', dark: '#265589', name: 'Blue' },
  red: { light: '#ffb0ca', dark: '#a23e5a', name: 'Pink' },
  purple: { light: '#d9b2ff', dark: '#505088', name: 'Purple' },
};

/** The styles offered in the selection bar, as calibre writes them. */
export const STYLES = [
  ...Object.keys(COLORS).map((which) => ({ type: 'builtin', kind: 'color', which })),
  {
    type: 'custom',
    kind: 'decoration',
    'text-decoration-line': 'underline',
    'text-decoration-style': 'solid',
    'text-decoration-color': 'red',
    friendly_name: 'Red underline',
  },
  { type: 'builtin', kind: 'decoration', which: 'wavy' },
  { type: 'builtin', kind: 'decoration', which: 'strikeout' },
];

export const DEFAULT_STYLE = STYLES[0];

const LAST_STYLE = 'pandora-last-highlight-style';

/** The style last picked, used when a note is added to text with no highlight yet. */
export function lastStyle() {
  try {
    const saved = JSON.parse(localStorage.getItem(LAST_STYLE) ?? 'null');
    return STYLES.find((s) => sameStyle(s, saved)) ?? DEFAULT_STYLE;
  } catch {
    return DEFAULT_STYLE;
  }
}

export function rememberStyle(/** @type {any} */ style) {
  try {
    localStorage.setItem(LAST_STYLE, JSON.stringify(style));
  } catch { }
}

const STYLE_KEYS = ['type', 'kind', 'which', 'light', 'dark', 'text-decoration-line', 'text-decoration-style', 'text-decoration-color'];

export function sameStyle(/** @type {any} */ a, /** @type {any} */ b) {
  return !!a && !!b && STYLE_KEYS.every((k) => (a[k] ?? null) === (b[k] ?? null));
}

/** How a style looks, boiled down: a fill colour, or a line of some shape and colour. */
export function lookOf(/** @type {any} */ style, dark = false) {
  const s = style ?? DEFAULT_STYLE;
  if (s.kind === 'decoration') {
    let line = s['text-decoration-line'] ?? 'underline';
    let shape = s['text-decoration-style'] ?? 'solid';
    let color = s['text-decoration-color'] ?? 'red';
    if (s.type === 'builtin') {
      // calibre's two built-in lines are both red.
      line = s.which === 'strikeout' ? 'line-through' : 'underline';
      shape = s.which === 'wavy' ? 'wavy' : 'solid';
      color = 'red';
    }
    return { fill: null, line: line.includes('line-through') ? 'strike' : shape === 'wavy' ? 'wavy' : 'under', color };
  }
  const fill =
    s.type === 'builtin'
      ? (COLORS[/** @type {keyof typeof COLORS} */ (s.which)] ?? COLORS.yellow)[dark ? 'dark' : 'light']
      : (dark ? s.dark : s.light) ?? s.light ?? s.dark ?? COLORS.yellow[dark ? 'dark' : 'light'];
  return { fill, line: null, color: fill };
}

/** A name for a style, for tooltips. */
export function styleName(/** @type {any} */ style) {
  if (style?.friendly_name) return style.friendly_name;
  if (style?.kind === 'decoration') return style.which === 'strikeout' ? 'Red strikeout' : 'Red wavy underline';
  return `${COLORS[/** @type {keyof typeof COLORS} */ (style?.which)]?.name ?? 'Yellow'} highlight`;
}

/**
 * A fill that tints the page under the text. On a light page the colour is multiplied in, so dark
 * text stays dark. On a dark page it is screened in, so light text stays light.
 */
function fill(/** @type {any} */ rects, /** @type {any} */ { color, dark }) {
  const g = Overlayer.highlight(rects, { color });
  g.style.opacity = '1';
  g.style.mixBlendMode = dark ? 'screen' : 'multiply';
  return g;
}

/** The colour of the * that marks a highlight with a note. */
const PIN_COLOR = { light: '#E4022B', dark: '#FF6B81' };

/** The first line of a highlight on screen, where its note marker goes. */
export function firstLine(/** @type {ArrayLike<DOMRect>} */ rects) {
  return Array.from(rects).find((r) => r.width > 0 && r.height > 0) ?? null;
}

/**
 * Where a note marker goes: just off the first line's top left, raised into the gap above the line.
 * A line that starts at the page's left edge has no room there, so its marker sits above its first
 * letter instead. `box` is where the pointer finds it.
 */
export function pinSpot(/** @type {DOMRect} */ line) {
  const outside = line.left >= 10;
  const x = outside ? line.left - 1 : line.left + 1;
  return {
    x,
    y: line.top + 5,
    anchor: outside ? 'end' : 'start',
    box: { left: outside ? x - 9 : x - 2, right: outside ? x + 2 : x + 9, top: line.top - 9, bottom: line.top + 6 },
  };
}

/** Wraps a draw function so a highlight with a note also gets a * at its top left corner. */
function withPin(/** @type {Function} */ shape) {
  return (/** @type {any} */ rects, /** @type {any} */ opts) => {
    const drawn = shape(rects, opts);
    const line = opts.pin && firstLine(rects);
    if (!line) return drawn;
    const spot = pinSpot(line);
    const g = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    const star = document.createElementNS('http://www.w3.org/2000/svg', 'text');
    star.setAttribute('x', String(spot.x));
    star.setAttribute('y', String(spot.y));
    star.setAttribute('text-anchor', spot.anchor);
    star.setAttribute('fill', opts.pin);
    star.setAttribute('font-size', '15');
    star.setAttribute('font-weight', '700');
    star.setAttribute('font-family', 'sans-serif');
    star.textContent = '*';
    g.append(drawn, star);
    return g;
  };
}

/** Draws a highlight with foliate's draw() from its 'draw-annotation' event. */
export function drawHighlight(/** @type {Function} */ draw, /** @type {any} */ style, /** @type {boolean} */ dark, hasNote = false) {
  const look = lookOf(style, dark);
  const pin = hasNote ? PIN_COLOR[dark ? 'dark' : 'light'] : null;
  if (look.fill) return draw(withPin(fill), { color: look.fill, dark, pin });
  const shapes = { under: Overlayer.underline, wavy: Overlayer.squiggly, strike: Overlayer.strikethrough };
  return draw(withPin(shapes[/** @type {'under'} */ (look.line)]), { color: look.color, width: 2, pin });
}

const unwrap = (/** @type {string} */ cfi) => cfi.replace(/^epubcfi\(/, '').replace(/\)$/, '');

/** calibre's CFIs start at the document, with /2 (and maybe an id) for <html>. foliate's don't. */
const fromCalibre = (/** @type {string} */ cfi) => cfi.replace(/^\/2(\[[^\]]*\])?(?=\/|$)/, '');

/** The chapter a highlight is in: found by its file, as calibre does, else by its place. */
export function sectionOf(/** @type {any} */ book, /** @type {any} */ hl) {
  const sections = book?.sections ?? [];
  const byName = hl.spine_name ? sections.findIndex((/** @type {any} */ s) => s?.id === hl.spine_name) : -1;
  const index = byName >= 0 ? byName : hl.spine_index;
  return Number.isInteger(index) && sections[index] ? index : -1;
}

/** foliate's range CFI for a calibre highlight, or null when it can't be placed in this book. */
export function cfiOf(/** @type {any} */ book, /** @type {any} */ hl) {
  const index = sectionOf(book, hl);
  if (index < 0 || !hl.start_cfi || !hl.end_cfi) return null;
  const base = unwrap(book.sections[index].cfi ?? CFI.fake.fromIndex(index));
  return `epubcfi(${base}!,${fromCalibre(hl.start_cfi)},${fromCalibre(hl.end_cfi)})`;
}

/** calibre's CFI for one end of a range in a chapter's document. */
function calibreEnd(/** @type {Range} */ range, /** @type {boolean} */ end) {
  const point = range.cloneRange();
  point.collapse(!end);
  return '/2' + unwrap(CFI.fromRange(point));
}

/** The labels of a contents entry and the entries it sits under, outermost first. */
function familyOf(/** @type {any[]} */ toc, /** @type {string} */ href) {
  /** @type {string[]} */
  const path = [];
  const walk = (/** @type {any[]} */ items) => {
    for (const item of items ?? []) {
      path.push(String(item.label ?? '').replace(/\s+/g, ' ').trim());
      if (item.href === href || walk(item.subitems)) return true;
      path.pop();
    }
    return false;
  };
  return href && walk(toc) ? path.filter(Boolean) : [];
}

/** A new highlight, in calibre's form, for a range the reader selected in chapter `index`. */
export function newHighlight(/** @type {any} */ view, /** @type {number} */ index, /** @type {Range} */ range, /** @type {any} */ style) {
  const text = range.toString().replace(/\s+/g, ' ').trim();
  return {
    type: 'highlight',
    uuid: crypto.randomUUID().replace(/-/g, ''),
    start_cfi: calibreEnd(range, false),
    end_cfi: calibreEnd(range, true),
    spine_index: index,
    spine_name: view.book.sections[index]?.id ?? '',
    highlighted_text: text,
    style,
    toc_family_titles: familyOf(view.book.toc, view.lastLocation?.tocItem?.href),
  };
}

/** Whether two highlights (as foliate CFIs) cover any of the same text. */
export function overlaps(/** @type {string} */ a, /** @type {string} */ b) {
  try {
    return CFI.compare(CFI.collapse(a, true), CFI.collapse(b)) > 0 && CFI.compare(CFI.collapse(b, true), CFI.collapse(a)) > 0;
  } catch {
    return false;
  }
}

/** Highlights in book order. Those that can't be placed go last. */
export function inBookOrder(/** @type {any} */ book, /** @type {any[]} */ list) {
  const keyed = list.map((hl) => ({ hl, cfi: cfiOf(book, hl) }));
  keyed.sort((a, b) => {
    if (!a.cfi || !b.cfi) return a.cfi ? -1 : b.cfi ? 1 : 0;
    try {
      return CFI.compare(CFI.collapse(a.cfi), CFI.collapse(b.cfi));
    } catch {
      return 0;
    }
  });
  return keyed.map((k) => k.hl);
}
