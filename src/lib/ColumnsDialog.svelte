<script>
import { onMount, onDestroy, tick } from 'svelte';
import { findColumn, defaultConfig, reconcile, typeLabel } from './columns.js';

let { config, onConfig, onClose, catalog } = $props();

// Only the columns this library has are listed. The order of any others is kept as it was.
const shown = $derived(config.order.filter((/** @type {string} */ k) => findColumn(catalog, k)));

/** @param {string[]} next */
function withOrder(next) {
  const set = new Set(next);
  return { ...config, order: [...next, ...config.order.filter((/** @type {string} */ k) => !set.has(k))] };
}

/** @type {HTMLDialogElement | undefined} */
let dlg = $state();
/** @type {HTMLElement | undefined} */
let listEl = $state();
onMount(() => dlg?.showModal());

/** @param {string} key */
function toggle(key) {
  const hidden = config.hidden.includes(key) ? config.hidden.filter((/** @type {string} */ k) => k !== key) : [...config.hidden, key];
  onConfig({ ...config, hidden });
}

// Reordering is done by dragging a row's grip. A pointer drag is used and not the browser's own
// drag and drop, which Tauri switches off on Windows. The grip also takes Up and Down from the
// keyboard.
let dragKey = $state(/** @type {string | null} */ (null));
let dropAt = $state(-1);

/** @param {PointerEvent} e @param {string} key */
function startDrag(e, key) {
  if (e.button !== 0) return;
  e.preventDefault();
  dragKey = key;
  dropAt = shown.indexOf(key);
  window.addEventListener('pointermove', moveDrag);
  window.addEventListener('pointerup', endDrag);
  window.addEventListener('pointercancel', cancelDrag);
}

/** @param {PointerEvent} e */
function moveDrag(e) {
  if (!listEl) return;
  const rows = [...listEl.querySelectorAll('li')];
  let at = rows.length;
  for (let i = 0; i < rows.length; i++) {
    const r = rows[i].getBoundingClientRect();
    if (e.clientY < r.top + r.height / 2) {
      at = i;
      break;
    }
  }
  dropAt = at;
  const box = listEl.getBoundingClientRect();
  if (e.clientY < box.top + 24) listEl.scrollTop -= 8;
    else if (e.clientY > box.bottom - 24) listEl.scrollTop += 8;
}

function stopListening() {
  window.removeEventListener('pointermove', moveDrag);
  window.removeEventListener('pointerup', endDrag);
  window.removeEventListener('pointercancel', cancelDrag);
}

function endDrag() {
  stopListening();
  if (dragKey !== null) {
    const from = shown.indexOf(dragKey);
    let to = dropAt;
    if (to > from) to -= 1;
    if (to !== from && to >= 0) {
      const order = shown.filter((/** @type {string} */ k) => k !== dragKey);
      order.splice(to, 0, dragKey);
      onConfig(withOrder(order));
    }
  }
  dragKey = null;
  dropAt = -1;
}

function cancelDrag() {
  stopListening();
  dragKey = null;
  dropAt = -1;
}

onDestroy(stopListening);

/** @param {string} key @param {number} delta */
async function move(key, delta) {
  const order = shown.slice();
  const at = order.indexOf(key);
  const to = at + delta;
  if (to < 0 || to >= order.length) return;
  [order[at], order[to]] = [order[to], order[at]];
  onConfig(withOrder(order));
  await tick();
  // The row was moved in the page, so the focus is put back on its grip.
  const grip = dlg?.querySelector(`[data-key="${key}"] .cd-grip`);
  if (grip instanceof HTMLElement) grip.focus();
}

/** @param {KeyboardEvent} e @param {string} key */
function gripKey(e, key) {
  if (e.key === 'ArrowUp') {
    e.preventDefault();
    move(key, -1);
  } else if (e.key === 'ArrowDown') {
    e.preventDefault();
    move(key, 1);
  }
}

function reset() {
  onConfig(reconcile(defaultConfig(), catalog));
}
</script>

<dialog bind:this={dlg} class="cd" aria-labelledby="cd-title" onclose={onClose} onclick={(e) => { if (e.target === dlg) dlg?.close(); }}>
  <div class="cd-body">
    <h2 id="cd-title">Columns</h2>
    <p class="cd-hint">Tick the columns to show. Drag a row by its grip to change the order.</p>
    <ul class="cd-list" bind:this={listEl} class:dragging={dragKey !== null}>
      {#each shown as key, i (key)}
        {@const col = findColumn(catalog, key)}
        {#if col}
          <li
            data-key={key}
            class:lifted={dragKey === key}
            class:before={dragKey !== null && dropAt === i && dropAt !== shown.indexOf(dragKey) && dropAt !== shown.indexOf(dragKey) + 1}
            class:after={dragKey !== null && i === shown.length - 1 && dropAt === shown.length && dropAt !== shown.indexOf(dragKey) + 1}
          >
            <button
              type="button"
              class="cd-grip"
              aria-label="Move {col.label}. Drag it, or press Up or Down."
              onpointerdown={(e) => startDrag(e, key)}
              onkeydown={(e) => gripKey(e, key)}
            >
              <svg width="12" height="16" viewBox="0 0 12 16" aria-hidden="true" fill="currentColor">
                <circle cx="3.5" cy="3" r="1.2" /><circle cx="8.5" cy="3" r="1.2" />
                <circle cx="3.5" cy="8" r="1.2" /><circle cx="8.5" cy="8" r="1.2" />
                <circle cx="3.5" cy="13" r="1.2" /><circle cx="8.5" cy="13" r="1.2" />
              </svg>
            </button>
            <label>
              <input type="checkbox" checked={!col.unsupported && !config.hidden.includes(key)} disabled={col.locked || col.unsupported} onchange={() => toggle(key)} />
              <span class:dim={col.unsupported}>{col.label}</span>
              {#if col.unsupported}<small>Not supported yet: it is built from a template Pandora cannot read</small>{:else if col.custom}<small>{typeLabel(col)}</small>{/if}
            </label>
          </li>
        {/if}
      {/each}
    </ul>
    <div class="cd-foot">
      <button type="button" class="zen-btn cd-reset" onclick={reset}>Reset to default</button>
      <div style="flex: 1;"></div>
      <button type="button" class="zen-btn cd-done" onclick={() => dlg?.close()}>Done</button>
    </div>
  </div>
</dialog>

<style>
.cd {
  padding: 0; border: 1px solid var(--zen-border); border-radius: 2px;
  background: var(--zen-panel); color: var(--zen-ink);
  width: 400px; max-width: calc(100vw - 48px); max-height: calc(100vh - 96px);
}
.cd:focus { outline: none; }
.cd::backdrop { background: rgba(27, 28, 30, 0.35); }
.cd-body { display: flex; flex-direction: column; padding: 24px; gap: 12px; max-height: calc(100vh - 96px); box-sizing: border-box; }
h2 { margin: 0; font-family: var(--zen-font-serif); font-weight: 400; font-size: 22px; }
.cd-hint { margin: 0; font-size: 13px; color: var(--zen-text-muted); }
.cd-list { list-style: none; margin: 0; padding: 0; overflow-y: auto; min-height: 0; border-top: 1px solid var(--zen-border); }
.cd-list.dragging { cursor: grabbing; user-select: none; }
.cd-list li { display: flex; align-items: center; border-bottom: 1px solid var(--zen-border); }
.cd-list li.lifted { background: #F7C7CE; }
.cd-list li.before { box-shadow: inset 0 2px 0 var(--zen-red); }
.cd-list li.after { box-shadow: inset 0 -2px 0 var(--zen-red); }
.cd-list label { flex: 1; display: flex; align-items: center; gap: 10px; padding: 8px 4px; font-size: 14px; cursor: pointer; }
.cd-list input { accent-color: var(--zen-red); }
.cd-list small { font-size: 11px; color: var(--zen-text-faint); }
.cd-list .dim { color: var(--zen-text-faint); }
.cd-grip {
  flex: none; width: 28px; height: 32px; padding: 0; border: none; border-radius: 2px; background: none;
  display: flex; align-items: center; justify-content: center;
  color: var(--zen-text-faint); cursor: grab; touch-action: none;
}
.cd-grip:hover, .cd-grip:focus { outline: none; background: #F7C7CE; color: var(--zen-ink); }
.cd-foot { display: flex; align-items: center; gap: 10px; padding-top: 4px; }
.cd-reset { height: 34px; padding: 0 12px; font-size: 13px; border-radius: 2px; color: var(--zen-text-secondary); }
.cd-reset:hover { background: #F7C7CE; }
.cd-done { height: 34px; padding: 0 18px; border-radius: 2px; background: var(--zen-red); color: #fff; font-size: 13px; font-weight: 500; }
</style>
