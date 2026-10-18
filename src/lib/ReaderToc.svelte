<script>
import { onMount, tick } from 'svelte';
import { fade, slide } from 'svelte/transition';
import { cubicOut } from 'svelte/easing';

// The reader's table of contents (T). Chapters are listed as the book names them, nested ones
// indented. Typing narrows the list, and the chapter being read is marked and selected first.
// It opens and closes with the same 70ms glide as the Ctrl+O picker.
const GLIDE = { duration: 70, easing: cubicOut };

let { toc = [], current = '', currentPath = '', source = 'toc', onPick, onClose } = $props();

/** Lowercase, without accents, so "emile" finds "Émile". */
const fold = (/** @type {string} */ s) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

/** @typedef {{ label: string, href: string, depth: number, key: string }} Row */

/** The nested table as one list, in reading order. An entry with no link is only a heading. */
function flatten(/** @type {any[]} */ items, depth = 0, out = /** @type {Row[]} */ ([])) {
  for (const item of items ?? []) {
    const label = String(item.label ?? '').replace(/\s+/g, ' ').trim();
    if (item.href) out.push({ label: label || 'Untitled', href: item.href, depth, key: fold(label) });
    flatten(item.subitems, depth + 1, out);
  }
  return out;
}

let query = $state('');
let selected = $state(0);
/** @type {HTMLInputElement | undefined} */
let searchEl = $state();
/** @type {HTMLElement | undefined} */
let panelEl = $state();
/** @type {HTMLElement | undefined} */
let listEl = $state();

let rows = $derived(flatten(toc));
let matches = $derived.by(() => {
  const words = fold(query).split(/\s+/).filter(Boolean);
  if (!words.length) return rows;
  return rows.filter((r) => words.every((w) => r.key.includes(w)));
});

// The row for the place being read: the entry the book itself marks, else the first one that leads
// into the section being read.
let currentIndex = $derived.by(() => {
  const exact = current ? rows.findIndex((r) => r.href === current) : -1;
  if (exact >= 0) return exact;
  const path = currentPath.split('#')[0];
  return path ? rows.findIndex((r) => r.href.split('#')[0] === path) : -1;
});

async function keepSelectedInView(center = false) {
  await tick();
  listEl?.querySelector('.selected')?.scrollIntoView({ block: center ? 'center' : 'nearest' });
}

function move(/** @type {number} */ by) {
  if (!matches.length) return;
  selected = Math.max(0, Math.min(selected + by, matches.length - 1));
  keepSelectedInView();
}

function onKeydown(/** @type {KeyboardEvent} */ e) {
  if (e.key === 'Escape') {
    e.preventDefault();
    onClose();
  } else if (e.key === 'ArrowDown') {
    e.preventDefault();
    move(1);
  } else if (e.key === 'ArrowUp') {
    e.preventDefault();
    move(-1);
  } else if (e.key === 'PageDown') {
    e.preventDefault();
    move(8);
  } else if (e.key === 'PageUp') {
    e.preventDefault();
    move(-8);
  } else if (e.key === 'Enter') {
    e.preventDefault();
    const row = matches[selected];
    if (row) onPick(row.href);
  }
  // Nothing typed here reaches the book behind.
  e.stopPropagation();
}

onMount(() => {
  const at = currentIndex;
  selected = at >= 0 ? at : 0;
  (searchEl ?? panelEl)?.focus();
  keepSelectedInView(true);
});
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class="backdrop" role="presentation" transition:fade|global={GLIDE} onclick={(e) => e.target === e.currentTarget && onClose()}>
  <div class="toc" role="dialog" aria-label="Table of contents" tabindex="-1" bind:this={panelEl} transition:slide|global={GLIDE} onkeydown={onKeydown}>
    {#if rows.length}
      <div class="head">
        <input
          class="zen-input search"
          type="text"
          autocomplete="off"
          placeholder="Search the contents"
          spellcheck="false"
          bind:this={searchEl}
          bind:value={query}
          oninput={() => (selected = 0)}
        />
      </div>
      <div class="list" bind:this={listEl}>
        {#if !matches.length}
          <div class="note">No chapters match.</div>
        {:else}
          {#each matches as row, i (i)}
            <button
              class="row"
              class:selected={i === selected}
              class:current={row === rows[currentIndex]}
              style:padding-inline-start="{11 + row.depth * 16}px"
              onclick={() => onPick(row.href)}
              onmousemove={() => (selected = i)}
            >
              <span class="label" dir="auto">{row.label}</span>
            </button>
          {/each}
        {/if}
      </div>
      {#if source !== 'toc'}
        <div class="source">{source === 'page' ? "Built from the book's own contents page." : "Built from the book's section titles."}</div>
      {/if}
    {:else}
      <div class="note">This book has no table of contents.</div>
    {/if}
  </div>
</div>

<style>
.backdrop {
  position: absolute; inset: 0; z-index: 2;
  display: flex; justify-content: center; align-items: flex-start;
  padding-top: 8vh;
  background: rgba(28, 27, 24, 0.18);
}
.toc {
  width: min(560px, calc(100% - 32px));
  max-height: 70%;
  display: flex; flex-direction: column;
  background: var(--zen-panel);
  border: 1px solid var(--zen-border); border-radius: 2px;
  box-shadow: 0 14px 34px rgba(27, 28, 30, 0.2);
  outline: none;
}
.head { display: flex; padding: 12px; border-bottom: 1px solid var(--zen-border); }
.search {
  flex: 1; min-width: 0; height: 32px; box-sizing: border-box; padding: 0 10px;
  font-family: var(--zen-font-sans); font-size: 14px; color: var(--zen-ink);
  background: var(--zen-panel); border: 1px solid var(--zen-border); border-radius: 2px;
}
.search:focus { outline: none; border-color: var(--zen-ink); }
.list { overflow-y: auto; min-height: 0; padding: 4px 0; }
.row {
  display: block; width: 100%; padding: 8px 14px; box-sizing: border-box;
  border: none; border-inline-start: 3px solid transparent; background: none;
  text-align: start; cursor: pointer;
  font-family: var(--zen-font-sans);
}
.row.selected { background: var(--zen-pill-bg); }
.row.current { border-inline-start-color: var(--zen-red); }
.label { font-size: 14px; color: var(--zen-ink); }
.row.current .label { font-weight: 600; }
.note { padding: 12px 14px; font-size: 13px; color: var(--zen-text-faint); }
.source { padding: 8px 14px; font-size: 12px; color: var(--zen-text-faint); border-top: 1px solid var(--zen-border); }
</style>
