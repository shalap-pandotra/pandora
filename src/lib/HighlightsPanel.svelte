<script>
import { onMount, tick } from 'svelte';
import { STYLES, lookOf, sameStyle, styleName } from './highlights.js';
import { define, wordIn } from './dictionary.js';

// The bar that comes up over selected text, or over a highlight that was clicked: colours and line
// styles, a note, the dictionary, copy, and delete for a highlight. The note and the definition
// open in the same place, in a wider box.

let {
  anchor, // { left, right, top, bottom } of the text, in window coordinates
  existing = null, // the highlight clicked, if it was one
  text = '',
  dark = false,
  language = '',
  onPick, // (style) => void
  onNote, // (notes) => void
  onDelete,
  onClose,
  onOpenLink, // (url) => void
} = $props();

const BAR_HEIGHT = 38;
const BOX_WIDTH = 340;
const GAP = 8;

let mode = $state(/** @type {'bar' | 'note' | 'define'} */ ('bar'));
let notes = $state('');
let copied = $state(false);
/** @type {{ state: 'loading' } | { state: 'none' } | { state: 'error' } | { state: 'found', entry: any } | null} */
let found = $state(null);
/** @type {HTMLElement | undefined} */
let boxEl = $state();
/** @type {HTMLTextAreaElement | undefined} */
let noteEl = $state();
let width = $state(0);
let height = $state(0);
/** @type {AbortController | undefined} */
let lookup;

let word = $derived(wordIn(text));

// Above the text when there is room, else below. Never past the window's edges.
let place = $derived.by(() => {
  const w = mode === 'bar' ? width || 300 : BOX_WIDTH;
  const h = mode === 'bar' ? BAR_HEIGHT : height || 200;
  const mid = (anchor.left + anchor.right) / 2;
  const x = Math.max(8, Math.min(mid - w / 2, window.innerWidth - w - 8));
  const above = anchor.top - GAP - h >= 8 || anchor.top > window.innerHeight - anchor.bottom;
  const y = above ? Math.max(8, anchor.top - GAP - h) : Math.min(anchor.bottom + GAP, window.innerHeight - h - 8);
  return { x, y, max: Math.max(140, (above ? anchor.top : window.innerHeight - anchor.bottom) - GAP - 16) };
});

async function openNote() {
  notes = existing?.notes ?? '';
  mode = 'note';
  await tick();
  noteEl?.focus();
}

function saveNote() {
  onNote(notes.trim());
}

async function openDefine() {
  if (!word) return;
  mode = 'define';
  found = { state: 'loading' };
  lookup?.abort();
  lookup = new AbortController();
  const mine = lookup;
  try {
    const entry = await define(word, language, mine.signal);
    if (lookup !== mine) return;
    found = entry ? { state: 'found', entry } : { state: 'none' };
  } catch (e) {
    if (lookup !== mine || /** @type {any} */ (e)?.name === 'AbortError') return;
    found = { state: 'error' };
  }
}

async function copy() {
  try {
    await navigator.clipboard.writeText(existing?.highlighted_text ?? text);
    copied = true;
    setTimeout(() => onClose(), 500);
  } catch {}
}

function onKeydown(/** @type {KeyboardEvent} */ e) {
  if (e.key === 'Escape') {
    e.preventDefault();
    if (mode === 'bar') onClose();
    else mode = 'bar';
  } else if (mode === 'note' && e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
    e.preventDefault();
    saveNote();
  }
  // Keys typed here never reach the book behind.
  e.stopPropagation();
}

onMount(() => {
  boxEl?.focus();
  return () => lookup?.abort();
});
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div
  class="annotator"
  class:wide={mode !== 'bar'}
  role="dialog"
  aria-label={mode === 'note' ? 'Note' : mode === 'define' ? 'Dictionary' : 'Highlight'}
  tabindex="-1"
  bind:this={boxEl}
  bind:clientWidth={width}
  bind:clientHeight={height}
  style:left="{place.x}px"
  style:top="{place.y}px"
  style:max-height={mode === 'bar' ? null : `${place.max}px`}
  onkeydown={onKeydown}
  onpointerdown={(e) => e.stopPropagation()}
>
  {#if mode === 'bar'}
    <div class="bar">
      {#each STYLES as style, i (i)}
        {@const look = lookOf(style, dark)}
        <button
          class="style"
          class:on={existing && sameStyle(existing.style, style)}
          title={styleName(style)}
          aria-label={styleName(style)}
          onclick={() => onPick(style)}
        >
          {#if look.fill}
            <span class="dot" style:background={look.fill}></span>
          {:else}
            <span class="line {look.line}" style:--line={look.color}>Ab</span>
          {/if}
        </button>
        {#if i === 4}<span class="sep"></span>{/if}
      {/each}
      <span class="sep"></span>
      <button class="act" onclick={openNote}>{existing?.notes ? 'Edit note' : 'Note'}</button>
      <button class="act" disabled={!word} title={word ? '' : 'Select a word or a short phrase to look it up'} onclick={openDefine}>Define</button>
      <button class="act" onclick={copy}>{copied ? 'Copied' : 'Copy'}</button>
      {#if existing}<button class="act del" onclick={onDelete}>Delete</button>{/if}
    </div>
  {:else if mode === 'note'}
    <div class="head">
      <span class="quote" dir="auto">{existing?.highlighted_text ?? text}</span>
    </div>
    <textarea class="note" dir="auto" rows="5" placeholder="Write a note" spellcheck="true" bind:this={noteEl} bind:value={notes}></textarea>
    <div class="foot">
      <span class="hint">Ctrl+Enter to save</span>
      <button class="btn" onclick={() => (mode = 'bar')}>Cancel</button>
      <button class="btn go" onclick={saveNote}>Save</button>
    </div>
  {:else}
    <div class="head">
      <span class="word" dir="auto">{found?.state === 'found' ? found.entry.word : word}</span>
      {#if found?.state === 'found' && found.entry.language && found.entry.language !== 'English'}
        <span class="lang">{found.entry.language}</span>
      {/if}
    </div>
    <div class="defs">
      {#if found?.state === 'loading'}
        <p class="quiet">Looking it up…</p>
      {:else if found?.state === 'none'}
        <p class="quiet">Wiktionary has no entry for this.</p>
      {:else if found?.state === 'error'}
        <p class="quiet">Couldn't reach Wiktionary. Check your internet connection.</p>
      {:else if found?.state === 'found'}
        {#each found.entry.parts as part, i (i)}
          <div class="part">
            {#if part.part}<div class="pos">{part.part}</div>{/if}
            <ol>
              {#each part.senses as sense, j (j)}
                <li>
                  <span dir="auto">{sense.text}</span>
                  {#if sense.example}<span class="ex" dir="auto">{sense.example}</span>{/if}
                </li>
              {/each}
            </ol>
          </div>
        {/each}
      {/if}
    </div>
    <div class="foot">
      {#if found?.state === 'found'}
        <button class="link" onclick={() => onOpenLink(found?.state === 'found' ? found.entry.url : '')}>Open in Wiktionary</button>
      {/if}
      <button class="btn" onclick={() => (mode = 'bar')}>Back</button>
    </div>
  {/if}
</div>

<style>
.annotator {
  position: fixed; z-index: 4;
  box-sizing: border-box;
  background: var(--zen-panel); color: var(--zen-ink);
  border: 1px solid var(--zen-border); border-radius: 6px;
  box-shadow: 0 6px 22px rgba(0, 0, 0, 0.12);
  font: 13px/1.45 var(--zen-font-sans);
  outline: none;
}
.annotator.wide { width: 340px; display: flex; flex-direction: column; overflow: hidden; }
.bar { display: flex; align-items: center; gap: 2px; height: 36px; padding: 0 6px; white-space: nowrap; }
.sep { width: 1px; height: 18px; margin: 0 4px; background: var(--zen-border); }
.style {
  display: grid; place-items: center; width: 26px; height: 26px; padding: 0;
  border: 1px solid transparent; border-radius: 4px; background: none; cursor: pointer;
}
.style:hover { background: var(--zen-pill-bg); }
.style.on { border-color: var(--zen-ink); }
.dot { width: 16px; height: 16px; border-radius: 50%; box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.12); }
.line { font: 600 12px/1 var(--zen-font-sans); color: var(--zen-ink); text-decoration-color: var(--line); text-decoration-thickness: 2px; }
.line.under { text-decoration-line: underline; }
.line.wavy { text-decoration-line: underline; text-decoration-style: wavy; text-decoration-thickness: 1px; }
.line.strike { text-decoration-line: line-through; }
.act {
  height: 26px; padding: 0 8px; border: none; border-radius: 4px; background: none;
  font: inherit; color: var(--zen-text-secondary); cursor: pointer;
}
.act:hover:not(:disabled) { background: var(--zen-pill-bg); color: var(--zen-ink); }
.act:disabled { color: var(--zen-text-faint); cursor: default; }
.act.del { color: var(--zen-red); }
.head { flex: none; display: flex; align-items: baseline; gap: 8px; padding: 10px 14px 6px; }
.quote {
  font-size: 12px; color: var(--zen-text-muted);
  display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden;
}
.word { font-size: 15px; font-weight: 600; }
.lang { font-size: 12px; color: var(--zen-text-faint); }
.note {
  flex: none; margin: 0 14px; padding: 8px 10px; box-sizing: border-box; resize: none;
  font: 13px/1.45 var(--zen-font-sans); color: var(--zen-ink);
  background: var(--zen-panel); border: 1px solid var(--zen-border); border-radius: 4px;
}
.note:focus { outline: none; border-color: var(--zen-ink); }
.defs { flex: 1 1 auto; min-height: 0; overflow-y: auto; padding: 0 14px; overscroll-behavior: none; }
.quiet { margin: 4px 0 8px; color: var(--zen-text-muted); }
.part + .part { margin-top: 8px; }
.pos { font-size: 12px; font-style: italic; color: var(--zen-text-muted); }
ol { margin: 2px 0 0; padding-inline-start: 20px; }
li + li { margin-top: 4px; }
.ex { display: block; margin-top: 1px; font-size: 12px; font-style: italic; color: var(--zen-text-muted); }
.foot { flex: none; display: flex; align-items: center; justify-content: flex-end; gap: 6px; padding: 10px 14px; }
.hint { margin-inline-end: auto; font-size: 11px; color: var(--zen-text-faint); }
.link { margin-inline-end: auto; padding: 0; border: none; background: none; font: inherit; font-size: 12px; color: #0ba6e9; cursor: pointer; }
.link:hover { text-decoration: underline; }
.btn {
  font: inherit; padding: 4px 12px; border-radius: 4px; cursor: pointer;
  color: var(--zen-text-secondary); background: transparent; border: 1px solid var(--zen-border);
}
.btn.go { color: #fff; background: var(--zen-red); border-color: var(--zen-red); }
</style>
