<script>
import { onMount } from 'svelte';
import { fade, slide } from 'svelte/transition';
import { cubicOut } from 'svelte/easing';

const GLIDE = { duration: 70, easing: cubicOut };

let { padding, twoColumns, lineStep = 0, lineMin = -2, lineMax = 10, theme = 'sepia-light', own = false, hasBook = false, onChange, onLayout, onLineStep, onTheme, onDefault, onReset, onClose } = $props();

const THEMES = [
  { key: 'light', label: 'Light' },
  { key: 'sepia-light', label: 'Sepia light' },
  { key: 'sepia-dark', label: 'Sepia dark' },
  { key: 'dark', label: 'Dark' },
];

const SIDES = [
  { key: 'top', label: 'Top' },
  { key: 'right', label: 'Right' },
  { key: 'bottom', label: 'Bottom' },
  { key: 'left', label: 'Left' },
];

/** @type {Record<string, string>} */
let drafts = $state({});
/** @type {Record<string, HTMLInputElement>} */
let inputs = $state({});

// Values changed elsewhere (another window, or a clamp) show up in every box but the one being typed in.
$effect(() => {
  for (const { key } of SIDES) {
    if (document.activeElement !== inputs[key]) drafts[key] = String(padding[key]);
  }
});

function valid(/** @type {string} */ text) {
  return /^\d{1,4}$/.test(text.trim());
}

function onInput(/** @type {string} */ key) {
  const text = drafts[key];
  if (valid(text)) onChange({ ...padding, [key]: Number(text.trim()) });
}

function onBlur(/** @type {string} */ key) {
  drafts[key] = String(padding[key]);
}

function onKeydown(/** @type {KeyboardEvent} */ e) {
  if (e.key === 'Escape' || (e.altKey && !e.ctrlKey && e.code === 'KeyS')) {
    e.preventDefault();
    e.stopPropagation();
    onClose();
    return;
  }
  // Ctrl shortcuts still reach the reader (font size, Ctrl+, to close, Ctrl+O). Nothing else
  // typed here reaches the book behind.
  if (!e.ctrlKey) e.stopPropagation();
}

onMount(() => inputs.top?.focus());
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class="backdrop" role="presentation" transition:fade|global={GLIDE} onclick={(e) => e.target === e.currentTarget && onClose()}>
  <div class="settings" role="dialog" aria-label="Reader settings" tabindex="-1" transition:slide|global={GLIDE} onkeydown={onKeydown}>
    <h2>Padding</h2>
    <div class="boxes">
      {#each SIDES as { key, label }}
        <label>
          <span>{label}</span>
          <input
            class="zen-input"
            class:invalid={!valid(drafts[key] ?? '')}
            type="text"
            inputmode="numeric"
            autocomplete="off"
            spellcheck="false"
            bind:this={inputs[key]}
            bind:value={drafts[key]}
            oninput={() => onInput(key)}
            onblur={() => onBlur(key)}
          />
        </label>
      {/each}
    </div>
    <h2 class="second">Layout</h2>
    <div class="choices" role="radiogroup" aria-label="Layout">
      <button class="zen-btn choice" role="radio" aria-checked={!twoColumns} class:on={!twoColumns} onclick={() => onLayout(false)}>One column</button>
      <button class="zen-btn choice" role="radio" aria-checked={twoColumns} class:on={twoColumns} onclick={() => onLayout(true)}>Two columns</button>
    </div>
    <h2 class="second">Theme</h2>
    <div class="choices" role="radiogroup" aria-label="Theme">
      {#each THEMES as { key, label }}
        <button class="zen-btn choice" role="radio" aria-checked={theme === key} class:on={theme === key} onclick={() => onTheme(key)}>{label}</button>
      {/each}
    </div>
    <h2 class="second">Line spacing</h2>
    <div class="spacing" role="group" aria-label="Line spacing">
      <button class="zen-btn step" aria-label="Tighter" disabled={lineStep <= lineMin} onclick={() => onLineStep(-1)}>−</button>
      <span class="value" aria-live="polite">{((10 + lineStep) / 10).toFixed(1)}</span>
      <button class="zen-btn step" aria-label="Looser" disabled={lineStep >= lineMax} onclick={() => onLineStep(1)}>+</button>
      <button class="zen-btn choice" disabled={lineStep === 0} onclick={() => onLineStep(-lineStep)}>Reset</button>
    </div>
    {#if hasBook}
      <h2 class="second">This book</h2>
      <p class="note">
        {own ? 'Uses its own settings.' : 'Uses the default settings.'}
        Changes here are for this book only. The theme is for every book.
      </p>
      <div class="choices">
        <button class="zen-btn choice" disabled={!own} onclick={onDefault}>Use as default</button>
        <button class="zen-btn choice" disabled={!own} onclick={onReset}>Reset to default</button>
      </div>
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
.settings {
  width: min(560px, calc(100% - 32px));
  max-height: 70%;
  overflow-y: auto;
  box-sizing: border-box;
  padding: 14px 24px 20px;
  background: var(--zen-panel);
  border: 1px solid var(--zen-border); border-radius: 2px;
  box-shadow: 0 14px 34px rgba(27, 28, 30, 0.2);
  outline: none;
}
h2 {
  margin: 0 0 12px;
  font-family: var(--zen-font-serif); font-weight: 300; font-size: 16px;
  transform: scaleY(1.15); transform-origin: left;
  color: var(--zen-ink);
}
.boxes { display: flex; gap: 16px; }
label { display: flex; flex-direction: column; gap: 4px; }
label span { font-size: 11px; color: var(--zen-text-muted); }
input {
  width: 64px; box-sizing: border-box; height: 30px; padding: 0 8px;
  font-family: var(--zen-font-sans); font-size: 13px; color: var(--zen-ink);
  background: var(--zen-panel);
  border: 1px solid var(--zen-border); border-radius: 2px;
}
input:focus { outline: none; border-color: var(--zen-ink); }
input.invalid { border-color: var(--zen-red); }
h2.second { margin-top: 16px; }
.choices { display: flex; flex-wrap: wrap; gap: 8px; }
.choice {
  height: 30px; padding: 0 12px; border-radius: 2px;
  border: 1px solid var(--zen-border); background: var(--zen-panel);
  font-size: 13px; color: var(--zen-text-secondary);
}
.choice.on { border-color: var(--zen-ink); color: var(--zen-ink); }
.choice:disabled, .step:disabled { opacity: 0.4; cursor: default; }
.spacing { display: flex; align-items: center; gap: 8px; }
.step {
  width: 30px; height: 30px; padding: 0; border-radius: 2px;
  border: 1px solid var(--zen-border); background: var(--zen-panel);
  font-size: 16px; color: var(--zen-text-secondary);
}
.value { min-width: 36px; text-align: center; font-size: 13px; color: var(--zen-ink); }
.note { margin: 0 0 10px; font-size: 12px; color: var(--zen-text-muted); }
</style>
