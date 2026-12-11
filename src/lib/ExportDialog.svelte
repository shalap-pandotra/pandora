<script>
import { onMount } from 'svelte';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { open } from '@tauri-apps/plugin-dialog';
import { revealItemInDir } from '@tauri-apps/plugin-opener';

// Saves books to a folder: the book file, its cover and a metadata.opf, the way calibre does.
// ids are the books to export and title names them in the heading.
let { ids, title, onClose } = $props();

const KEY = 'pandora.export';
const LAYOUTS = [
  { value: 'calibre', label: 'Author / Title / Title - Author' },
  { value: 'author_title', label: 'Author / Title' },
  { value: 'flat', label: 'All in one folder' }
];

function loadSaved() {
  try {
    const s = JSON.parse(localStorage.getItem(KEY) ?? 'null');
    return {
      dest: typeof s?.dest === 'string' ? s.dest : '',
      layout: LAYOUTS.some((l) => l.value === s?.layout) ? s.layout : 'calibre',
      cover: s?.cover !== false,
      opf: s?.opf !== false,
      embed: s?.embed !== false
    };
  } catch {
    return { dest: '', layout: 'calibre', cover: true, opf: true, embed: true };
  }
}

function saveSettings() {
  try {
    localStorage.setItem(KEY, JSON.stringify({ dest, layout, cover, opf, embed }));
  } catch {}
}

const saved = loadSaved();
let dest = $state(saved.dest);
let layout = $state(saved.layout);
let cover = $state(saved.cover);
let opf = $state(saved.opf);
let embed = $state(saved.embed);
let format = $state('epub');

/** @type {HTMLDialogElement | undefined} */
let dlg = $state();
/** @type {'setup' | 'working' | 'done'} */
let step = $state('setup');
/** @type {{ total: number, ok: number, problems: number, items: any[], error: string } | null} */
let plan = $state(null);
let progress = $state({ done: 0, total: 0 });
/** @type {{ exported: number, skipped: { title: string, reason: string }[], notes: { title: string, reason: string }[], dest: string } | null} */
let report = $state(null);
let error = $state('');

onMount(() => dlg?.showModal());

// The preview follows the choices.
let seq = 0;
$effect(() => {
  const options = { dest, format, layout, cover, opf, embed };
  if (step !== 'setup') return;
  const mine = ++seq;
  const timer = setTimeout(async () => {
    try {
      const result = await invoke('export_plan', { ids, options });
      if (mine === seq) plan = /** @type {any} */ (result);
    } catch (e) {
      if (mine === seq) plan = { total: ids.length, ok: 0, problems: 0, items: [], error: String(e) };
    }
  }, 150);
  return () => clearTimeout(timer);
});

async function browse() {
  const picked = await open({ directory: true, multiple: false, defaultPath: dest || undefined });
  if (typeof picked === 'string') dest = picked;
}

async function run() {
  saveSettings();
  error = '';
  progress = { done: 0, total: ids.length };
  step = 'working';
  const unlisten = await listen('export-progress', (e) => (progress = /** @type {any} */ (e.payload)));
  try {
    report = /** @type {any} */ (await invoke('export_books', { ids, options: { dest, format, layout, cover, opf, embed } }));
    step = 'done';
  } catch (e) {
    error = String(/** @type {any} */ (e)?.message ?? e);
    step = 'setup';
  } finally {
    unlisten();
  }
}

async function reveal() {
  if (!report) return;
  try {
    await revealItemInDir(report.dest);
  } catch {}
}

const canExport = $derived.by(() => {
  const p = /** @type {any} */ (plan);
  return step === 'setup' && !!p && !p.error && p.ok > 0;
});
</script>

<dialog
  bind:this={dlg}
  class="ed"
  aria-labelledby="ed-title"
  onclose={onClose}
  oncancel={(e) => { if (step === 'working') e.preventDefault(); }}
  onclick={(e) => { if (e.target === dlg && step !== 'working') dlg?.close(); }}
>
  <div class="ed-body">
    <h2 id="ed-title">{ids.length === 1 ? `Export ${title}` : `Export ${ids.length} books`}</h2>

    {#if step === 'setup'}
      <div class="row">
        <label for="ed-dest">Folder</label>
        <div class="dest">
          <input id="ed-dest" type="text" class="zen-input" bind:value={dest} spellcheck="false" autocomplete="off" placeholder="set path..." />
          <button type="button" class="zen-btn small" onclick={browse}>Browse…</button>
        </div>
      </div>

      <div class="two">
        <div class="row">
          <label for="ed-format">Format</label>
          <select id="ed-format" class="zen-input" bind:value={format}>
            <option value="epub">EPUB</option>
          </select>
        </div>
        <div class="row">
          <label for="ed-layout">Folder layout</label>
          <select id="ed-layout" class="zen-input" bind:value={layout}>
            {#each LAYOUTS as l}<option value={l.value}>{l.label}</option>{/each}
          </select>
        </div>
      </div>

      <div class="checks">
        <label><input type="checkbox" bind:checked={cover} /> Save the cover</label>
        <label><input type="checkbox" bind:checked={opf} /> Save a metadata file (metadata.opf)</label>
      </div>

      <div class="preview" aria-live="polite">
        {#if !plan}
          <p class="note">Checking…</p>
        {:else if plan.error}
          <p class="note">{plan.error}</p>
        {:else}
          <p class="note">
            {plan.ok} of {plan.total} can be exported{plan.problems ? `, ${plan.problems} will be skipped` : ''}.
          </p>
          <ul>
            {#each plan.items as item (item.book_id)}
              <li class:bad={item.status !== 'ok'}>
                <span class="t">{item.title}</span>
                <span class="f">{item.status === 'ok' ? item.file : item.message}</span>
              </li>
            {/each}
          </ul>
          {#if plan.items.length < plan.total}<p class="note">Only some are listed.</p>{/if}
        {/if}
      </div>

      {#if error}<p class="err">{error}</p>{/if}

      <div class="foot">
        <div style="flex: 1;"></div>
        <button type="button" class="zen-btn small" onclick={() => dlg?.close()}>Cancel</button>
        <button type="button" class="zen-btn primary" disabled={!canExport} onclick={run}>Export</button>
      </div>
    {:else if step === 'working'}
      <p class="note">Exporting… {progress.done} of {progress.total}</p>
      <div class="bar"><div class="fill" style="width: {progress.total ? (100 * progress.done) / progress.total : 0}%;"></div></div>
    {:else if report}
      <p class="done">
        Exported {report.exported} {report.exported === 1 ? 'book' : 'books'}{report.skipped.length ? `, ${report.skipped.length} skipped` : ''}.
      </p>
      {#if report.skipped.length}
        <ul class="preview skipped">
          {#each report.skipped.slice(0, 200) as s}
            <li class="bad"><span class="t">{s.title}</span><span class="f">{s.reason}</span></li>
          {/each}
        </ul>
      {/if}
      {#if report.notes.length}
        <p class="note">Exported, but with something left undone:</p>
        <ul class="preview skipped">
          {#each report.notes.slice(0, 200) as n}
            <li class="bad"><span class="t">{n.title}</span><span class="f">{n.reason}</span></li>
          {/each}
        </ul>
      {/if}
      <div class="foot">
        <button type="button" class="zen-btn small" onclick={reveal}>Open folder</button>
        <div style="flex: 1;"></div>
        <button type="button" class="zen-btn primary" onclick={() => dlg?.close()}>Done</button>
      </div>
    {/if}
  </div>
</dialog>

<style>
.ed {
  padding: 0; border: 1px solid var(--zen-border); border-radius: 2px;
  background: var(--zen-panel); color: var(--zen-ink);
  width: 560px; max-width: calc(100vw - 48px); max-height: calc(100vh - 96px);
}
.ed:focus { outline: none; }
.ed::backdrop { background: rgba(27, 28, 30, 0.35); }
.ed-body { display: flex; flex-direction: column; gap: 14px; padding: 24px; max-height: calc(100vh - 96px); box-sizing: border-box; }
h2 { margin: 0; font-family: var(--zen-font-serif); font-weight: 400; font-size: 22px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.row { display: flex; flex-direction: column; gap: 4px; min-width: 0; flex: 1; }
.row > label { font-size: 12px; color: var(--zen-text-muted); }
.two { display: flex; gap: 14px; }
.dest { display: flex; gap: 8px; }
.dest input { flex: 1; min-width: 0; }
input.zen-input, select.zen-input {
  height: 34px; box-sizing: border-box; padding: 0 10px; font: inherit; font-size: 13px;
  border: 1px solid var(--zen-border); border-radius: 2px; background: var(--zen-bg); color: var(--zen-ink);
}
input.zen-input:focus, select.zen-input:focus { outline: none; background: #F7C7CE; }
.checks { display: flex; flex-direction: column; gap: 6px; font-size: 13px; }
.checks label { display: flex; align-items: center; gap: 8px; cursor: pointer; }
.checks input { accent-color: var(--zen-red); }
.preview { min-height: 0; overflow-y: auto; border-top: 1px solid var(--zen-border); }
.note { margin: 8px 0; font-size: 13px; color: var(--zen-text-muted); }
.done { margin: 4px 0; font-size: 15px; }
.preview ul, ul.preview { list-style: none; margin: 0; padding: 0; }
.preview li { display: flex; gap: 12px; justify-content: space-between; padding: 5px 0; font-size: 12px; border-bottom: 1px solid var(--zen-border); }
.preview .t { flex: none; max-width: 40%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.preview .f { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--zen-text-muted); }
.preview li.bad .f { color: var(--zen-red); }
.err { margin: 0; font-size: 13px; color: var(--zen-red); }
.foot { display: flex; align-items: center; gap: 10px; }
.small { height: 34px; padding: 0 12px; font-size: 13px; border-radius: 2px; color: var(--zen-text-secondary); }
.small:hover { background: #F7C7CE; }
.primary { height: 34px; padding: 0 18px; border-radius: 2px; background: var(--zen-red); color: #fff; font-size: 13px; font-weight: 500; }
.primary:disabled { opacity: 0.4; cursor: default; }
.bar { height: 4px; background: var(--zen-border); border-radius: 2px; overflow: hidden; }
.fill { height: 100%; background: var(--zen-red); }
</style>
