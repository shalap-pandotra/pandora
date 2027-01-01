<script>
import { onMount, tick } from 'svelte';
import { fade, slide } from 'svelte/transition';
import { cubicOut } from 'svelte/easing';
import { lookOf, styleName } from './highlights.js';

// Every highlight in the book (H), in book order, with its note. Typing narrows the list, Enter
// or a click goes to the highlight, and Delete deletes the selected one.
const GLIDE = { duration: 70, easing: cubicOut };

let { highlights = [], dark = false, place = 'pandora', onPick, onDelete, onClose } = $props();

const fold = (/** @type {string} */ s) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

let query = $state('');
let selected = $state(0);
/** @type {HTMLInputElement | undefined} */
let searchEl = $state();
/** @type {HTMLElement | undefined} */
let listEl = $state();

let matches = $derived.by(() => {
  const words = fold(query).split(/\s+/).filter(Boolean);
  if (!words.length) return highlights;
  return highlights.filter((/** @type {any} */ hl) => {
    const key = fold(`${hl.highlighted_text ?? ''} ${hl.notes ?? ''}`);
    return words.every((w) => key.includes(w));
  });
});

async function keepSelectedInView() {
  await tick();
  listEl?.querySelector('.selected')?.scrollIntoView({ block: 'nearest' });
}

function move(/** @type {number} */ by) {
  if (!matches.length) return;
  selected = Math.max(0, Math.min(selected + by, matches.length - 1));
  keepSelectedInView();
}

function remove(/** @type {any} */ hl) {
  onDelete(hl);
  selected = Math.max(0, Math.min(selected, matches.length - 2));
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
  } else if (e.key === 'Enter') {
    e.preventDefault();
    const hl = matches[selected];
    if (hl) onPick(hl);
  } else if (e.key === 'Delete' && (!query || e.target !== searchEl)) {
    e.preventDefault();
    const hl = matches[selected];
    if (hl) remove(hl);
  }
  e.stopPropagation();
}

onMount(() => searchEl?.focus());
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class="backdrop" role="presentation" transition:fade|global={GLIDE} onclick={(e) => e.target === e.currentTarget && onClose()}>
  <div class="panel" role="dialog" aria-label="Highlights" tabindex="-1" transition:slide|global={GLIDE} onkeydown={onKeydown}>
    {#if highlights.length}
      <div class="head">
        <input
          class="zen-input search"
          type="text"
          autocomplete="off"
          placeholder="Search highlights and notes"
          spellcheck="false"
          bind:this={searchEl}
          bind:value={query}
          oninput={() => (selected = 0)}
        />
      </div>
      <div class="list" bind:this={listEl}>
        {#if !matches.length}
          <div class="note">No highlights match.</div>
        {:else}
          {#each matches as hl, i (hl.uuid)}
            {@const look = lookOf(hl.style, dark)}
            <div
              class="row"
              class:selected={i === selected}
              role="button"
              tabindex="-1"
              onclick={() => onPick(hl)}
              onkeydown={() => {}}
              onmousemove={() => (selected = i)}
            >
              <span class="mark" title={styleName(hl.style)}>
                {#if look.fill}
                  <span class="dot" style:background={look.fill}></span>
                {:else}
                  <span class="line {look.line}" style:--line={look.color}>Ab</span>
                {/if}
              </span>
              <span class="body">
                {#if hl.toc_family_titles?.length}<span class="where" dir="auto">{hl.toc_family_titles.at(-1)}</span>{/if}
                <span class="text" dir="auto">{hl.highlighted_text}</span>
                {#if hl.notes}<span class="notes" dir="auto">{hl.notes}</span>{/if}
              </span>
              <button
                class="del"
                title="Delete"
                aria-label="Delete highlight"
                onclick={(e) => {
                  e.stopPropagation();
                  remove(hl);
                }}>&times;</button
              >
            </div>
          {/each}
        {/if}
      </div>
    {:else}
      <div class="note">No highlights yet. Select some text to add one.</div>
    {/if}
    <div class="source">
      {place === 'calibre' ? 'Saved in your calibre library, shared with calibre’s viewer.' : 'Saved in Pandora.'}
    </div>
  </div>
</div>

<style>
.backdrop {
  position: absolute; inset: 0; z-index: 2;
  display: flex; justify-content: center; align-items: flex-start;
  padding-top: 8vh;
  background: rgba(28, 27, 24, 0.18);
}
.panel {
  width: min(560px, calc(100% - 32px));
  max-height: 70%;
  display: flex; flex-direction: column;
  background: var(--zen-panel);
  border: 1px solid var(--zen-border); border-radius: 2px;
  box-shadow: 0 14px 34px rgba(27, 28, 30, 0.2);
  outline: none;
  font-family: var(--zen-font-sans);
}
.head { display: flex; padding: 12px; border-bottom: 1px solid var(--zen-border); }
.search {
  flex: 1; min-width: 0; height: 32px; box-sizing: border-box; padding: 0 10px;
  font-family: var(--zen-font-sans); font-size: 14px; color: var(--zen-ink);
  background: var(--zen-panel); border: 1px solid var(--zen-border); border-radius: 2px;
}
.search:focus { outline: none; border-color: var(--zen-ink); }
.list { overflow-y: auto; min-height: 0; padding: 4px 0; }
.row { display: flex; align-items: flex-start; gap: 10px; padding: 9px 10px 9px 14px; cursor: pointer; }
.row.selected { background: var(--zen-pill-bg); }
.mark { flex: none; display: grid; place-items: center; width: 18px; height: 20px; }
.dot { width: 12px; height: 12px; border-radius: 50%; box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.12); }
.line { font: 600 11px/1 var(--zen-font-sans); color: var(--zen-ink); text-decoration-color: var(--line); text-decoration-thickness: 2px; }
.line.under { text-decoration-line: underline; }
.line.wavy { text-decoration-line: underline; text-decoration-style: wavy; text-decoration-thickness: 1px; }
.line.strike { text-decoration-line: line-through; }
.body { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
.where { font-size: 11px; color: var(--zen-text-faint); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.text {
  font-size: 14px; color: var(--zen-ink);
  display: -webkit-box; -webkit-line-clamp: 3; line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden;
}
.notes { font-size: 13px; font-style: italic; color: var(--zen-text-muted); white-space: pre-wrap; }
.del {
  flex: none; width: 24px; height: 24px; padding: 0; visibility: hidden;
  border: none; border-radius: 3px; background: none;
  font: 600 18px/24px var(--zen-font-sans); color: var(--zen-text-muted); cursor: pointer;
}
.row.selected .del { visibility: visible; }
.del:hover { background: var(--zen-border); color: var(--zen-ink); }
.note { padding: 12px 14px; font-size: 13px; color: var(--zen-text-faint); }
.source { padding: 8px 14px; font-size: 12px; color: var(--zen-text-faint); border-top: 1px solid var(--zen-border); }
</style>
