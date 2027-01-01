// Looking words up in Wiktionary.
//
// The English Wiktionary's REST API gives a word's definitions in every language it has them in,
// keyed by language code. Definitions and examples arrive as HTML. Only their text is kept, parsed
// with DOMParser, which never runs scripts or loads anything, and shown as plain text.

const API = 'https://en.wiktionary.org/api/rest_v1/page/definition/';
const PAGE = 'https://en.wiktionary.org/wiki/';
const MAX_PARTS = 4;
const MAX_SENSES = 5;

/** @typedef {{ part: string, senses: { text: string, example: string }[] }} Part */
/** @typedef {{ word: string, language: string, parts: Part[], url: string }} Entry */

/** The word or short phrase to look up in a selection, or '' if it is too long to be one. */
export function wordIn(/** @type {string} */ text) {
  const word = text
    .replace(/\s+/g, ' ')
    .trim()
    // Quotes and punctuation picked up at the edges of a selection.
    .replace(/^[\s"'“”‘’«»()[\]{}.,;:!?—–-]+|[\s"'“”‘’«»()[\]{}.,;:!?—–-]+$/gu, '');
  return word && word.length <= 60 && word.split(' ').length <= 4 ? word : '';
}

function textOf(/** @type {string} */ html) {
  const doc = new DOMParser().parseFromString(`<body>${html ?? ''}</body>`, 'text/html');
  // Nested lists under a definition are quotations and sub-senses, too long for a popup.
  doc.body.querySelectorAll('ul, ol, dl, style, .HQToggle').forEach((el) => el.remove());
  return (doc.body.textContent ?? '').replace(/\s+/g, ' ').trim();
}

async function fetchWord(/** @type {string} */ word, /** @type {AbortSignal} */ signal) {
  const res = await fetch(API + encodeURIComponent(word.replace(/ /g, '_')), { signal, headers: { Accept: 'application/json' } });
  if (res.status === 404) return null;
  if (!res.ok) throw new Error(`Wiktionary answered ${res.status}`);
  return res.json();
}

/** The languages to show, best first: the book's own, then English. */
function pickLanguage(/** @type {any} */ data, /** @type {string} */ bookLanguage) {
  const code = (bookLanguage || 'en').toLowerCase().split(/[-_]/)[0];
  for (const c of [code, 'en']) if (Array.isArray(data[c]) && data[c].length) return data[c];
  return Object.values(data).find((v) => Array.isArray(v) && v.length) ?? null;
}

/**
 * Definitions for a word, or null when Wiktionary has none. The word is tried as selected, then in
 * lower case (a word at the start of a sentence). Throws when Wiktionary can't be reached.
 * @returns {Promise<Entry | null>}
 */
export async function define(/** @type {string} */ word, /** @type {string} */ bookLanguage, /** @type {AbortSignal} */ signal) {
  const tries = [word];
  if (word.toLowerCase() !== word) tries.push(word.toLowerCase());
  for (const w of tries) {
    const data = await fetchWord(w, signal);
    const list = data && pickLanguage(data, bookLanguage);
    if (!list) continue;
    /** @type {Part[]} */
    const parts = [];
    for (const item of list.slice(0, MAX_PARTS)) {
      const senses = [];
      for (const d of item.definitions ?? []) {
        const text = textOf(d.definition);
        if (!text) continue;
        const example = d.parsedExamples?.[0]?.example ?? d.examples?.[0] ?? '';
        senses.push({ text, example: textOf(example) });
        if (senses.length === MAX_SENSES) break;
      }
      if (senses.length) parts.push({ part: item.partOfSpeech ?? '', senses });
    }
    if (parts.length) return { word: w, language: list[0]?.language ?? '', parts, url: PAGE + encodeURIComponent(w.replace(/ /g, '_')) };
  }
  return null;
}
