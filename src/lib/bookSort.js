// Sorting for the book list. It works on the books already loaded, so it is instant even for a
// library of tens of thousands. A book with nothing in the sorted field always goes last, whichever
// way the list is sorted.

const collator = new Intl.Collator(undefined, { sensitivity: 'base', numeric: true });

/** @param {any} s */
const text = (s) => (s ? String(s) : null);

/** @type {Record<string, (b: any) => string | number | null>} */
const KEY = {
  title: (b) => text(b.title_sort || b.title),
  authors: (b) => text(b.author_sort || b.authors),
  series: (b) => text(b.series),
  tags: (b) => (b.tags.length ? b.tags.slice().sort(collator.compare).join(', ') : null),
  rating: (b) => (b.rating ? b.rating : null)
};

/**
 * Returns a new, sorted list. A column whose values are not loaded, or an unknown one, gives the
 * list as it came. extra holds the values of the remote columns, a map of book id to value each.
 * @param {any[]} list
 * @param {{ key: string, dir: string }} sort
 * @param {Record<string, Map<number, any>>} [extra]
 */
export function sortBooks(list, sort, extra) {
  /** @type {((b: any) => string | number | null) | undefined} */
  let keyOf = KEY[sort?.key];
  if (!keyOf) {
    const map = extra?.[sort?.key];
    if (!map) return list.slice();
    keyOf = (b) => {
      const cell = map.get(b.id);
      if (!cell) return null;
      return cell.num ?? (cell.text || null);
    };
  }
  const sign = sort.dir === 'desc' ? -1 : 1;
  const rows = list.map((book, i) => ({ book, k: keyOf(book), t: text(book.title_sort || book.title) ?? '', i }));
  rows.sort((a, b) => {
    if (a.k === null || b.k === null) {
      if (a.k !== b.k) return a.k === null ? 1 : -1;
    } else {
      const c = typeof a.k === 'number' ? a.k - /** @type {number} */ (b.k) : collator.compare(a.k, /** @type {string} */(b.k));
      if (c) return c * sign;
    }
    if (sort.key === 'series') {
      const d = (a.book.series_index ?? 0) - (b.book.series_index ?? 0);
      if (d) return d * sign;
    }
    return collator.compare(a.t, b.t) || a.i - b.i;
  });
  return rows.map((r) => r.book);
}
