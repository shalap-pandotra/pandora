<script>
// The book editor's TOC panel: shows the book's table of contents as a list to edit, and can
// generate a new one from the book's pages. Nothing changes in the book until Apply, and even
// then only as edits in the editor, which are written on save.
import { invoke } from '@tauri-apps/api/core';
import { onMount, tick } from 'svelte';

/** @typedef {{ title: string, target: string, level: number, add_id?: any }} Entry */

/**
 * @type {{
 *   page: string,
 *   onPreview: (target: string) => void,
 *   onApply: (entries: Entry[]) => Promise<boolean>,
 *   onClose: () => void,
 * }}
 */
let { page, onPreview, onApply, onClose } = $props();

/** @type {Entry[]} */
let entries = $state([]);
/** The TOC as the book has it, for Revert. */
/** @type {Entry[]} */
let original = [];
let source = $state('');
let selected = $state(-1);
let busy = $state(false);
let message = $state('');
let messageIsError = $state(false);
let number = $state(false);
/** How the list was last generated, so ticking the numbering box can generate it again. */
let lastMode = '';
/** @type {HTMLDivElement | undefined} */
let listEl = $state();

const SOURCES = /** @type {Record<string, string>} */ ({
  nav: "From the book's nav document",
  ncx: "From the book's NCX",
  none: 'This book has no TOC yet',
});

const copy = (/** @type {Entry[]} */ list) => list.map((e) => ({ ...e }));
const baseName = (/** @type {string} */ target) => {
  const [path, fragment] = target.split('#');
  const name = path.split('/').pop() || path;
  return fragment ? `${name}#${fragment}` : name;
};

onMount(() => {
  invoke('editor_toc')
    .then((/** @type {any} */ read) => {
      original = read.entries;
      entries = copy(read.entries);
      source = read.source;
    })
    .catch((e) => say(String(e), true));
});

function say(/** @type {string} */ text, error = false) {
  message = text;
  messageIsError = error;
}

/** No entry may sit more than one level below the entry before it, and the first is at the top. */
function settle() {
  let last = -1;
  for (const e of entries) {
    e.level = Math.max(0, Math.min(e.level, last + 1));
    last = e.level;
  }
}

async function generate(/** @type {string} */ mode) {
  busy = true;
  say('');
  try {
    const made = /** @type {Entry[]} */ (await invoke('editor_toc_generate', { mode, number }));
    if (!made.length) {
      say(mode === 'headings' ? 'No headings found.' : mode === 'lines' ? 'No chapter-like lines found.' : 'Nothing found.');
      return;
    }
    entries = made;
    selected = -1;
    lastMode = mode;
    say(`Generated ${made.length} ${made.length === 1 ? 'entry' : 'entries'}. Check them, then Apply.`);
  } catch (e) {
    say(String(e), true);
  } finally {
    busy = false;
  }
}

function revert() {
  lastMode = '';
  entries = copy(original);
  selected = -1;
  say("Back to the book's TOC.");
}

async function focusRow(/** @type {number} */ i) {
  selected = i;
  await tick();
  listEl?.querySelectorAll('input')[i]?.focus();
}

function move(/** @type {number} */ i, /** @type {number} */ by) {
  const j = i + by;
  if (j < 0 || j >= entries.length) return;
  [entries[i], entries[j]] = [entries[j], entries[i]];
  settle();
  focusRow(j);
}

function shift(/** @type {number} */ i, /** @type {number} */ by) {
  const before = i > 0 ? entries[i - 1].level : -1;
  entries[i].level = Math.max(0, Math.min(entries[i].level + by, before + 1));
  // Entries after it that were inside it follow, staying no deeper than the one before them.
  settle();
}

function remove(/** @type {number} */ i) {
  entries.splice(i, 1);
  settle();
  if (entries.length) focusRow(Math.min(i, entries.length - 1));
  else selected = -1;
}

/** Adds an entry for the page shown in the preview, after the selected one, at its level. */
function add() {
  if (!page) return;
  const at = selected >= 0 ? selected + 1 : entries.length;
  const level = selected >= 0 ? entries[selected].level : 0;
  entries.splice(at, 0, { title: 'New entry', target: page, level });
  settle();
  focusRow(at).then(() => listEl?.querySelectorAll('input')[at]?.select());
}

function onRowKey(/** @type {KeyboardEvent} */ e, /** @type {number} */ i) {
  if (!e.altKey) {
    if (e.key === 'ArrowDown' && i < entries.length - 1) {
      e.preventDefault();
      focusRow(i + 1);
    } else if (e.key === 'ArrowUp' && i > 0) {
      e.preventDefault();
      focusRow(i - 1);
    }
    return;
  }
  const actions = /** @type {Record<string, () => void>} */ ({
    ArrowUp: () => move(i, -1),
    ArrowDown: () => move(i, 1),
    ArrowLeft: () => shift(i, -1),
    ArrowRight: () => shift(i, 1),
  });
  if (actions[e.key]) {
    e.preventDefault();
    actions[e.key]();
  }
}

async function apply() {
  if (entries.some((e) => !e.title.trim())) {
    say('Every entry needs a title.', true);
    return;
  }
  busy = true;
  try {
    if (await onApply($state.snapshot(entries))) {
      original = copy(entries);
      say('Applied. Save the book to keep it.');
    }
  } finally {
    busy = false;
  }
}
</script>

<div class="toc">
  <div class="head">
    <div>
      <h2>Table of contents</h2>
      <span class="source">{SOURCES[source] ?? ''}</span>
    </div>
    <button class="close" aria-label="Close the TOC editor" onclick={onClose}>×</button>
  </div>

  <div class="generate">
    <span class="label">Generate</span>
    <button class="zen-btn tool" disabled={busy} onclick={() => generate('auto')} title="Headings, else chapter lines, else one entry per page">Auto</button>
    <button class="zen-btn tool" disabled={busy} onclick={() => generate('headings')}>From headings</button>
    <button class="zen-btn tool" disabled={busy} onclick={() => generate('lines')} title="Lines like Chapter 12, Part Two or XV">From chapter lines</button>
    <button class="zen-btn tool" disabled={busy} onclick={() => generate('pages')}>One per page</button>
    <label class="check">
      <input
        type="checkbox"
        bind:checked={number}
        onchange={() => (lastMode === 'pages' || lastMode === 'auto') && generate(lastMode)}
      />
      Name pages Chapter 1, 2, 3
    </label>
  </div>

  <div class="list" bind:this={listEl}>
    {#each entries as entry, i}
      <div class="row" class:on={i === selected} style="padding-left: {12 + entry.level * 22}px">
        <input
          class="title"
          bind:value={entry.title}
          aria-label="Entry title"
          onfocus={() => {
            selected = i;
            onPreview(entry.target);
          }}
          onkeydown={(e) => onRowKey(e, i)}
        />
        <span class="target" title={entry.target}>{baseName(entry.target)}</span>
        <span class="actions">
          <button title="Move up (Alt+Up)" aria-label="Move up" disabled={i === 0} onclick={() => move(i, -1)}>↑</button>
          <button title="Move down (Alt+Down)" aria-label="Move down" disabled={i === entries.length - 1} onclick={() => move(i, 1)}>↓</button>
          <button title="Outdent (Alt+Left)" aria-label="Outdent" disabled={entry.level === 0} onclick={() => shift(i, -1)}>←</button>
          <button title="Indent (Alt+Right)" aria-label="Indent" disabled={i === 0 || entry.level > entries[i - 1].level} onclick={() => shift(i, 1)}>→</button>
          <button title="Delete" aria-label="Delete" onclick={() => remove(i)}>×</button>
        </span>
      </div>
    {:else}
      <div class="empty">No entries. Generate a TOC, or add one for the page in the preview.</div>
    {/each}
  </div>

  <div class="foot">
    <button class="zen-btn tool" disabled={!page || busy} onclick={add}>Add entry for this page</button>
    <button class="zen-btn tool" disabled={busy} onclick={revert}>Revert</button>
    <span class="message" class:error={messageIsError}>{message}</span>
    <button class="zen-btn tool primary" disabled={busy || !entries.length} onclick={apply}>Apply to book</button>
  </div>
</div>

<style>
.toc { position: absolute; inset: 0; z-index: 2; display: flex; flex-direction: column; background: var(--zen-panel); font-family: var(--zen-font-sans); }
.head { flex: none; display: flex; align-items: flex-start; justify-content: space-between; padding: 14px 16px 8px; }
h2 { margin: 0; font-size: 15px; font-weight: 500; color: var(--zen-ink); }
.source { font-size: 12px; color: var(--zen-text-faint); }
.close {
  width: 26px; height: 26px; padding: 0; border: none; border-radius: 2px; background: none;
  font-size: 18px; line-height: 1; color: var(--zen-text-faint); cursor: pointer;
}
.close:hover { background: rgba(27, 28, 30, 0.08); color: var(--zen-ink); }
.generate { flex: none; display: flex; flex-wrap: wrap; align-items: center; gap: 6px; padding: 4px 16px 12px; border-bottom: 1px solid var(--zen-border); }
.label { font-size: 12px; color: var(--zen-text-muted); margin-right: 2px; }
.tool {
  height: 28px; padding: 0 10px; border-radius: 2px;
  border: 1px solid var(--zen-border); background: var(--zen-panel);
  font-size: 12px; color: var(--zen-text-secondary);
}
.tool:disabled { opacity: 0.4; cursor: default; }
.tool.primary { background: var(--zen-red); border-color: var(--zen-red); color: white; font-weight: 500; }
.check { display: flex; align-items: center; gap: 5px; margin-left: 6px; font-size: 12px; color: var(--zen-text-muted); }
.check input { accent-color: var(--zen-red); }
.list { flex: 1; min-height: 0; overflow-y: auto; padding: 6px 0; }
.row { display: flex; align-items: center; gap: 8px; height: 32px; padding-right: 10px; box-sizing: border-box; }
.row:hover { background: rgba(27, 28, 30, 0.04); }
.row.on, .row.on:hover { background: #F7C7CE; }
.title {
  flex: 1; min-width: 80px; height: 24px; padding: 0 6px; box-sizing: border-box;
  border: 1px solid transparent; border-radius: 2px; background: transparent;
  font-family: var(--zen-font-sans); font-size: 13px; color: var(--zen-ink);
}
.title:hover { border-color: var(--zen-border); }
.title:focus { outline: none; border-color: var(--zen-red); background: var(--zen-panel); }
.target { flex: none; max-width: 38%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 11px; color: var(--zen-text-faint); }
.actions { flex: none; display: flex; gap: 1px; visibility: hidden; }
.row:hover .actions, .row.on .actions { visibility: visible; }
.actions button {
  width: 22px; height: 22px; padding: 0; border: none; border-radius: 2px; background: none;
  font-size: 13px; color: var(--zen-text-muted); cursor: pointer;
}
.actions button:hover:not(:disabled) { background: rgba(27, 28, 30, 0.08); color: var(--zen-ink); }
.actions button:disabled { opacity: 0.3; cursor: default; }
.empty { padding: 24px 16px; font-size: 13px; color: var(--zen-text-muted); text-align: center; }
.foot { flex: none; display: flex; align-items: center; gap: 6px; padding: 10px 16px; border-top: 1px solid var(--zen-border); }
.message { flex: 1; min-width: 0; font-size: 12px; color: var(--zen-text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.message.error { color: var(--zen-red); }
</style>
