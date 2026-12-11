
export const CATALOG = [
  { key: 'num', label: '#', width: 52, align: 'right', sortable: false },
  { key: 'cover', label: 'Cover', width: 64, sortable: false },
  { key: 'title', label: 'Title', width: 320, sortable: true, locked: true },
  { key: 'authors', label: 'Author(s)', width: 220, sortable: true },
  { key: 'series', label: 'Series', width: 200, sortable: true },
  { key: 'tags', label: 'Tags', width: 260, sortable: true },
  { key: 'rating', label: 'Rating', width: 100, sortable: true },
  // These need their own read from the library, so they are marked remote.
  { key: 'publisher', label: 'Publisher', width: 180, sortable: true, remote: true },
  { key: 'pubdate', label: 'Published', width: 110, sortable: true, remote: true },
  { key: 'timestamp', label: 'Date added', width: 110, sortable: true, remote: true },
  { key: 'last_modified', label: 'Modified', width: 110, sortable: true, remote: true },
  { key: 'languages', label: 'Languages', width: 130, sortable: true, remote: true },
  { key: 'formats', label: 'Formats', width: 120, sortable: true, remote: true },
  { key: 'size', label: 'Size', width: 90, align: 'right', sortable: true, remote: true }
];

// Shown the first time. Anything else in the catalog starts hidden.
const DEFAULT_VISIBLE = ['num', 'cover', 'title', 'authors', 'series', 'tags'];

export const MIN_WIDTH = 40;
export const MAX_WIDTH = 1200;

const CONFIG_KEY = 'pandora.table';
const SORT_KEY = 'pandora.sort';
const VIEW_KEY = 'pandora.view';

/** @param {string} key */
const isCustomKey = (key) => typeof key === 'string' && key.startsWith('#');

/** Whether a column's values come from a separate read of the library. @param {string} key */
export function isRemote(key) {
  return isCustomKey(key) || !!CATALOG.find((c) => c.key === key)?.remote;
}

/** @param {any[]} catalog @param {string} key */
export function findColumn(catalog, key) {
  return catalog.find((c) => c.key === key);
}

/** @param {string} key @param {any[]} [catalog] */
export function columnLabel(key, catalog = CATALOG) {
  return findColumn(catalog, key)?.label ?? key;
}

/** Turns what the library reports about its custom columns into catalog entries. @param {{ key: string, label: string, datatype: string, multiple?: boolean, supported?: boolean }[]} list */
export function customColumnDefs(list) {
  return list.map((c) => ({
    key: c.key,
    label: c.label,
    width: 160,
    sortable: c.supported !== false,
    remote: true,
    custom: true,
    unsupported: c.supported === false,
    datatype: c.datatype,
    multiple: !!c.multiple,
    align: ['int', 'float', 'rating'].includes(c.datatype) ? 'right' : undefined
  }));
}

/** What kind of column a custom one is, in words. @param {any} col */
export function typeLabel(col) {
  /** @type {Record<string, string>} */
  const names = {
    text: col.multiple ? 'Comma separated text' : 'Text',
    enumeration: 'Fixed set of values',
    series: 'Series-like text',
    int: 'Integer',
    float: 'Floating point number',
    bool: 'Yes/No',
    datetime: 'Date',
    rating: 'Rating',
    comments: 'Long text',
    composite: 'Composite'
  };
  return `Custom · ${names[col.datatype] ?? 'Other'}`;
}

/** @param {number} w */
export function clampWidth(w) {
  return Math.max(MIN_WIDTH, Math.min(MAX_WIDTH, Math.round(w)));
}

export function defaultConfig() {
  return {
    order: CATALOG.map((c) => c.key),
    hidden: CATALOG.map((c) => c.key).filter((k) => !DEFAULT_VISIBLE.includes(k)),
    widths: /** @type {Record<string, number>} */ ({})
  };
}

export function loadConfig() {
  const base = defaultConfig();
  try {
    const raw = JSON.parse(localStorage.getItem(CONFIG_KEY) ?? 'null');
    if (!raw || typeof raw !== 'object') return base;
    const known = new Set(base.order);
    // A custom column is kept even though this library may not have it. Another one might.
    const keep = (/** @type {string} */ k) => known.has(k) || isCustomKey(k);
    const order = (Array.isArray(raw.order) ? raw.order : []).filter(
      (/** @type {string} */ k, /** @type {number} */ i, /** @type {string[]} */ a) => keep(k) && a.indexOf(k) === i
    );
    const hidden = Array.isArray(raw.hidden)
      ? raw.hidden.filter((/** @type {string} */ k) => keep(k) && !CATALOG.find((c) => c.key === k)?.locked)
      : base.hidden.slice();
    // A column added in a later version shows up at the end, hidden unless it is a default one.
    for (const k of base.order) {
      if (!order.includes(k)) {
        order.push(k);
        if (!DEFAULT_VISIBLE.includes(k)) hidden.push(k);
      }
    }
    /** @type {Record<string, number>} */
    const widths = {};
    for (const [k, w] of Object.entries(raw.widths ?? {})) {
      if (keep(k) && typeof w === 'number' && Number.isFinite(w)) widths[k] = clampWidth(w);
    }
    return { order, hidden, widths };
  } catch {
    return base;
  }
}

/**
 * Adds the columns of the open library that the settings have not seen yet, hidden. Gives back the
 * same object when there is nothing to add.
 * @param {ReturnType<typeof defaultConfig>} config @param {any[]} catalog
 */
export function reconcile(config, catalog) {
  const have = new Set(config.order);
  const add = catalog.map((c) => c.key).filter((k) => !have.has(k));
  if (!add.length) return config;
  return {
    ...config,
    order: [...config.order, ...add],
    hidden: [...config.hidden, ...add.filter((k) => !DEFAULT_VISIBLE.includes(k))]
  };
}

/** @param {ReturnType<typeof defaultConfig>} config */
export function saveConfig(config) {
  try {
    localStorage.setItem(CONFIG_KEY, JSON.stringify(config));
  } catch { }
}

export function loadSort() {
  try {
    const s = JSON.parse(localStorage.getItem(SORT_KEY) ?? 'null');
    const ok = s && (isCustomKey(s.key) || CATALOG.find((c) => c.key === s.key)?.sortable);
    if (ok && (s.dir === 'asc' || s.dir === 'desc')) return { key: s.key, dir: s.dir };
  } catch { }
  return { key: 'title', dir: 'asc' };
}

/** @param {{ key: string, dir: string }} sort */
export function saveSort(sort) {
  try {
    localStorage.setItem(SORT_KEY, JSON.stringify(sort));
  } catch { }
}

export function loadView() {
  try {
    return localStorage.getItem(VIEW_KEY) === 'table' ? 'table' : 'grid';
  } catch {
    return 'grid';
  }
}

/** @param {string} view */
export function saveView(view) {
  try {
    localStorage.setItem(VIEW_KEY, view);
  } catch { }
}

/**
 * The text a cell shows. The cover and the row number are drawn by the table itself. The remote
 * columns are looked up in extra, which holds a map of book id to value for each of them.
 * @param {any} book @param {string} key @param {Record<string, Map<number, any>>} [extra]
 */
export function cellText(book, key, extra) {
  switch (key) {
    case 'title':
      return book.title;
    case 'authors':
      return book.authors;
    case 'series':
      return book.series ? (book.series_index ? `${book.series} [${book.series_index}]` : book.series) : '';
    case 'tags':
      return book.tags.join(', ');
    case 'rating':
      return book.rating ? '★'.repeat(Math.floor(book.rating / 2)) : '';
    default:
      return extra?.[key]?.get(book.id)?.text ?? '';
  }
}
