<script>
import { untrack, tick } from 'svelte';
import { convertFileSrc } from '@tauri-apps/api/core';
import VirtualList from './VirtualList.svelte';
import { findColumn, clampWidth, cellText } from './columns.js';

// The list view: one row per book, with a header that stays at the top. The body is one stop in the
// tab order. Up and Down move between rows, Shift extends the selection, Ctrl+A selects all,
// Space toggles the current row and Enter opens the book.
let { books = [], selectedId = null, selectedIds = new Set(), sort, onSort, onSelection, onOpen, config, onConfig, onAddColumns, catalog, extra = {} } = $props();

const HEAD_H = 32;

/** @type {HTMLElement | undefined} */
let bodyEl = $state();
/** @type {HTMLElement | undefined} */
let menuEl = $state();
let drag = $state(/** @type {{ key: string, startX: number, startWidth: number, width: number } | null} */ (null));
let menu = $state(/** @type {{ x: number, y: number, col: any } | null} */ (null));
let innerWidth = $state(0);
let innerHeight = $state(0);
let anchor = -1;
/** @type {HTMLElement | null} */
let menuReturn = null;

const cols = $derived(
  config.order
.filter((/** @type {string} */ k) => !config.hidden.includes(k) && findColumn(catalog, k) && !findColumn(catalog, k)?.unsupported)
    .map((/** @type {string} */ k) => {
      const def = findColumn(catalog, k);
      const width = drag?.key === k ? drag.width : (config.widths[k] ?? def?.width ?? 120);
      return { ...def, width };
    })
);
const hasCover = $derived(cols.some((c) => c.key === 'cover'));
const rowHeight = $derived(hasCover ? 64 : 32);
const template = $derived(cols.map((c, i) => (i === cols.length - 1 ? `minmax(${c.width}px, 1fr)` : `${c.width}px`)).join(' '));
const total = $derived(cols.reduce((s, c) => s + c.width, 0));

const current = $derived.by(() => {
  const at = books.findIndex((b) => b.id === selectedId);
  return at >= 0 ? at : 0;
});

function scroller() {
  let node = bodyEl?.parentElement ?? null;
  while (node) {
    const oy = getComputedStyle(node).overflowY;
    if (oy === 'auto' || oy === 'scroll') return node;
    node = node.parentElement;
  }
  return null;
}

/** Scrolls just far enough for a row to be fully in view, below the header. @param {number} index */
function scrollToRow(index) {
  const parent = scroller();
  if (!parent || !bodyEl) return;
  const top = bodyEl.getBoundingClientRect().top - parent.getBoundingClientRect().top + index * rowHeight;
  const bottom = top + rowHeight;
  if (top < HEAD_H) parent.scrollTop += top - HEAD_H;
    else if (bottom > parent.clientHeight) parent.scrollTop += bottom - parent.clientHeight;
}

// After a sort the selected book has moved, so the list follows it.
$effect(() => {
  sort.key;
  sort.dir;
  untrack(() => tick().then(() => scrollToRow(current)));
});

/** @param {number} a @param {number} b */
function rangeIds(a, b) {
  const ids = new Set();
  for (let k = Math.min(a, b); k <= Math.max(a, b); k++) if (books[k]) ids.add(books[k].id);
  return ids;
}

function anchorIndex() {
  return anchor >= 0 && anchor < books.length ? anchor : current;
}

/** @param {MouseEvent} e @param {number} i */
function pick(e, i) {
  const book = books[i];
  /** @type {Set<number>} */
  let ids;
  if (e.shiftKey) {
    ids = rangeIds(anchorIndex(), i);
    if (e.ctrlKey || e.metaKey) for (const id of selectedIds) ids.add(id);
  } else if (e.ctrlKey || e.metaKey) {
    ids = new Set(selectedIds);
    if (ids.has(book.id)) ids.delete(book.id);
      else ids.add(book.id);
    anchor = i;
  } else {
    ids = new Set([book.id]);
    anchor = i;
  }
  onSelection?.(ids, book);
}

/** @param {KeyboardEvent} e */
function onKey(e) {
  if (!books.length || e.altKey) return;
  const key = e.key;
  if ((e.ctrlKey || e.metaKey) && key.toLowerCase() === 'a') {
    e.preventDefault();
    onSelection?.(new Set(books.map((b) => b.id)), books[current]);
    return;
  }
  if (e.ctrlKey || e.metaKey) return;
  if (key === 'Enter') {
    e.preventDefault();
    onOpen?.();
    return;
  }
  if (key === ' ') {
    e.preventDefault();
    const book = books[current];
    const ids = new Set(selectedIds);
    if (ids.has(book.id)) ids.delete(book.id);
      else ids.add(book.id);
    anchor = current;
    onSelection?.(ids, book);
    return;
  }
  const parent = scroller();
  const page = Math.max(1, Math.floor(((parent?.clientHeight ?? 400) - HEAD_H) / rowHeight) - 1);
  /** @type {Record<string, number>} */
  const steps = { ArrowUp: -1, ArrowDown: 1, PageUp: -page, PageDown: page, Home: -Infinity, End: Infinity };
  const step = steps[key];
  if (step === undefined) return;
  e.preventDefault();
  const to = Math.max(0, Math.min(books.length - 1, current + step));
  let ids;
  if (e.shiftKey) {
    ids = rangeIds(anchorIndex(), to);
  } else {
    ids = new Set([books[to].id]);
    anchor = to;
  }
  onSelection?.(ids, books[to]);
  scrollToRow(to);
}

// Header: click sorts, right click opens the menu, the grip at the edge changes the width.
/** @param {any} col */
function headClick(col) {
  if (!col.sortable) return;
  onSort?.({ key: col.key, dir: sort.key === col.key && sort.dir === 'asc' ? 'desc' : 'asc' });
}

/** @param {PointerEvent} e @param {any} col */
function gripDown(e, col) {
  e.preventDefault();
  e.stopPropagation();
  const grip = /** @type {HTMLElement} */ (e.currentTarget);
  grip.setPointerCapture(e.pointerId);
  drag = { key: col.key, startX: e.clientX, startWidth: col.width, width: col.width };
}

/** @param {PointerEvent} e */
function gripMove(e) {
  if (!drag) return;
  drag = { ...drag, width: clampWidth(drag.startWidth + e.clientX - drag.startX) };
}

function gripUp() {
  if (!drag) return;
  const { key, width } = drag;
  drag = null;
  onConfig?.({ ...config, widths: { ...config.widths, [key]: width } });
}

/** @param {string} key */
function gripReset(key) {
  const widths = { ...config.widths };
  delete widths[key];
  onConfig?.({ ...config, widths });
}

/** @param {MouseEvent} e @param {any} col */
function openMenu(e, col) {
  e.preventDefault();
  const el = /** @type {HTMLElement} */ (e.currentTarget);
  let x = e.clientX;
  let y = e.clientY;
  if (!x && !y) {
    // Opened from the keyboard, so it appears under the header cell.
    const r = el.getBoundingClientRect();
    x = r.left;
    y = r.bottom;
  }
  menuReturn = el;
  menu = { x, y, col };
}

$effect(() => {
  if (menu && menuEl) /** @type {HTMLElement | null} */ (menuEl.querySelector('button:not(:disabled)'))?.focus();
});

/** @param {boolean} refocus */
function closeMenu(refocus) {
  menu = null;
  if (refocus) menuReturn?.focus();
}

/** @param {KeyboardEvent} e */
function onMenuKey(e) {
  const items = menuEl ? [...menuEl.querySelectorAll('button:not(:disabled)')] : [];
  const at = items.indexOf(/** @type {any} */ (document.activeElement));
  if (e.key === 'ArrowDown') {
    e.preventDefault();
    /** @type {HTMLElement} */ (items[(at + 1) % items.length])?.focus();
  } else if (e.key === 'ArrowUp') {
    e.preventDefault();
    /** @type {HTMLElement} */ (items[(at - 1 + items.length) % items.length])?.focus();
  } else if (e.key === 'Escape') {
    e.preventDefault();
    e.stopPropagation();
    closeMenu(true);
  } else if (e.key === 'Tab') {
    e.preventDefault();
    closeMenu(true);
  }
}

/** @param {'asc' | 'desc'} dir */
function menuSort(dir) {
  const col = menu?.col;
  closeMenu(true);
  if (col) onSort?.({ key: col.key, dir });
}

function menuColumns() {
  closeMenu(false);
  onAddColumns?.();
}
</script>

<svelte:window
  bind:innerWidth
  bind:innerHeight
  onresize={() => (menu = null)}
  onpointerdown={(e) => {
    if (menu && !(e.target instanceof Node && menuEl?.contains(e.target))) menu = null;
  }}
/>

<div class="t-root" role="grid" aria-label="Books" aria-rowcount={books.length + 1} style="min-width: {total}px;">
  <div class="t-head" role="row" style="grid-template-columns: {template}; height: {HEAD_H}px;">
    {#each cols as col (col.key)}
      <div class="t-th" role="columnheader" aria-sort={sort.key === col.key ? (sort.dir === 'asc' ? 'ascending' : 'descending') : 'none'}>
        <button
          type="button"
          class="th-btn"
          class:right={col.align === 'right'}
          class:sorted={sort.key === col.key}
          onclick={() => headClick(col)}
          oncontextmenu={(e) => openMenu(e, col)}
        >
          <span class="th-label">{col.label}</span>
          {#if sort.key === col.key}<svg class="th-arrow" width="9" height="9" viewBox="0 0 10 10" aria-hidden="true"><path d={sort.dir === 'asc' ? 'M5 2L9 8H1z' : 'M5 8L1 2H9z'} fill="currentColor" /></svg>{/if}
        </button>
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <span
          class="grip"
          title="Drag to resize. Double-click to reset."
          onpointerdown={(e) => gripDown(e, col)}
          onpointermove={gripMove}
          onpointerup={gripUp}
          onpointercancel={gripUp}
          ondblclick={() => gripReset(col.key)}
        ></span>
      </div>
    {/each}
  </div>

  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions, a11y_role_supports_aria_props -->
  <div
    class="t-body"
    role="rowgroup"
    tabindex="0"
    bind:this={bodyEl}
    aria-activedescendant={books[current] ? `row-${books[current].id}` : undefined}
    onkeydown={onKey}
  >
    {#key rowHeight}
      {#key books}
        <VirtualList items={books} itemHeight={rowHeight}>
          {#snippet row(book, i)}
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions, a11y_interactive_supports_focus -->
            <div
              class="t-row"
              class:sel={selectedIds.has(book.id)}
              class:cur={i === current}
              role="row"
              id="row-{book.id}"
              aria-selected={selectedIds.has(book.id)}
              style="grid-template-columns: {template}; height: {rowHeight}px;"
              onclick={(e) => pick(e, i)}
              ondblclick={() => onOpen?.()}
            >
              {#each cols as col (col.key)}
                {#if col.key === 'num'}
                  <div class="td num" role="gridcell">{i + 1}</div>
                {:else if col.key === 'cover'}
                  <div class="td cv" role="gridcell">
                    {#if book.cover_path}
                      <img src={convertFileSrc(book.cover_path) + '?v=' + book.cover_version} alt="" loading="lazy" draggable="false" />
                    {:else}
                      <div class="cv-fallback"></div>
                    {/if}
                  </div>
                {:else}
                  <div class="td" class:main={col.key === 'title'} class:right={col.align === 'right'} role="gridcell">{cellText(book, col.key, extra)}</div>
                {/if}
              {/each}
            </div>
          {/snippet}
        </VirtualList>
      {/key}
    {/key}
  </div>
</div>

{#if menu}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    class="menu"
    role="menu"
    tabindex="-1"
    bind:this={menuEl}
    style="left: {Math.max(4, Math.min(menu.x, innerWidth - 224))}px; top: {Math.max(4, Math.min(menu.y, innerHeight - 140))}px;"
    onkeydown={onMenuKey}
  >
    <button type="button" role="menuitem" class="zen-btn mi" disabled={!menu.col.sortable} onclick={() => menuSort('asc')}>
      Sort ascending{sort.key === menu.col.key && sort.dir === 'asc' ? '  ✓' : ''}
    </button>
    <button type="button" role="menuitem" class="zen-btn mi" disabled={!menu.col.sortable} onclick={() => menuSort('desc')}>
      Sort descending{sort.key === menu.col.key && sort.dir === 'desc' ? '  ✓' : ''}
    </button>
    <div class="mi-sep" role="separator"></div>
    <button type="button" role="menuitem" class="zen-btn mi" onclick={menuColumns}>Add your own columns…</button>
  </div>
{/if}

<style>
.t-root { position: relative; }
.t-head {
  position: sticky; top: 0; z-index: 2;
  display: grid; box-sizing: border-box;
  background: color-mix(in srgb, var(--zen-ink) 7%, var(--zen-bg));
  border-bottom: 1px solid color-mix(in srgb, var(--zen-ink) 30%, var(--zen-bg));
}
.t-th { position: relative; min-width: 0; display: flex; }
.th-btn {
  flex: 1; min-width: 0; display: flex; align-items: center; gap: 6px;
  padding: 0 12px; border: none; border-radius: 0; background: none; cursor: pointer;
  font: inherit; font-size: 12px; font-weight: 500; color: var(--zen-ink); text-align: left;
}
.th-btn.right { justify-content: flex-end; }
.th-btn:hover { background: #F7C7CE; }
.th-btn:focus { outline: none; background: #F7C7CE; }
.th-btn.sorted { background: #F7C7CE; font-weight: 600; }
.th-label { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.th-arrow { flex: none; }
.grip { position: absolute; right: 0; top: 0; bottom: 0; width: 8px; cursor: col-resize; touch-action: none; }
.grip::after { content: ''; position: absolute; right: 0; top: 25%; height: 50%; border-left: 1px solid var(--zen-border); }
.grip:hover::after { border-left-color: var(--zen-red); }

.t-body:focus { outline: none; }
.t-row {
  width: 100%; display: grid; box-sizing: border-box; align-items: center;
  border-bottom: 1px solid var(--zen-border); cursor: default; user-select: none;
}
.t-row:hover { background: rgba(27, 28, 30, 0.04); }
.t-row.sel, .t-row.sel:hover { background: #F7C7CE; }
.t-body:focus .t-row.cur { box-shadow: inset 2px 0 0 var(--zen-red); }
.td {
  min-width: 0; padding: 0 12px; font-size: 13px; color: var(--zen-text-secondary);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.td.main { color: var(--zen-ink); font-size: 14px; }
.td.right { text-align: right; }
.td.num { text-align: right; color: var(--zen-text-faint); font-size: 12px; }
.td.cv { display: flex; align-items: center; justify-content: center; padding: 0; }
.td.cv img, .cv-fallback {
  height: 52px; aspect-ratio: 2 / 3; border-radius: 2px; object-fit: cover; display: block;
  box-shadow: 0 2px 5px rgba(27, 28, 30, 0.14);
}
.cv-fallback { background: var(--zen-red-dark); }

.menu {
  position: fixed; z-index: 50; width: 220px; padding: 4px 0; box-sizing: border-box;
  background: var(--zen-panel); border: 1px solid var(--zen-border); border-radius: 2px;
  box-shadow: 0 8px 24px rgba(27, 28, 30, 0.18);
}
.menu:focus { outline: none; }
.mi {
  display: block; width: 100%; height: 30px; padding: 0 14px; border: none; border-radius: 0;
  text-align: left; font-size: 13px; color: var(--zen-ink); background: none; cursor: pointer;
}
.mi:hover:not(:disabled), .mi:focus { background: #F7C7CE; outline: none; }
.mi:disabled { opacity: 0.35; cursor: default; }
.mi-sep { height: 1px; margin: 4px 0; background: var(--zen-border); }
</style>
