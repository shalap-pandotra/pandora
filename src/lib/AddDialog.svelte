<script>
import { onMount } from 'svelte';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

// Adds the chosen EPUB files to the library and says how it went.
// files are full paths. onClose gets the number of books that were added.
let { files, onClose } = $props();

/** @type {HTMLDialogElement | undefined} */
let dlg = $state();
/** @type {'working' | 'done'} */
let step = $state('working');
let progress = $state({ done: 0, total: 0 });
/** @type {{ added: { id: number, title: string }[], skipped: { file: string, reason: string }[], notes: { file: string, reason: string }[] } | null} */
let report = $state(null);
let error = $state('');

onMount(async () => {
  dlg?.showModal();
  const unlisten = await listen('add-progress', (e) => (progress = /** @type {any} */ (e.payload)));
  try {
    report = /** @type {any} */ (await invoke('add_books', { files }));
  } catch (e) {
    error = String(/** @type {any} */ (e)?.message ?? e);
  } finally {
    unlisten();
    step = 'done';
  }
});

function close() {
  dlg?.close();
}
</script>

<dialog
  bind:this={dlg}
  class="ed"
  aria-labelledby="ad-title"
  onclose={() => onClose(report?.added.length ?? 0)}
  oncancel={(e) => { if (step === 'working') e.preventDefault(); }}
  onclick={(e) => { if (e.target === dlg && step !== 'working') close(); }}
>
  <div class="ed-body">
    <h2 id="ad-title">{files.length === 1 ? 'Add a book' : `Add ${files.length} books`}</h2>

    {#if step === 'working'}
      <p class="note">Adding… {progress.done} of {progress.total}</p>
      <div class="bar"><div class="fill" style="width: {progress.total ? (100 * progress.done) / progress.total : 0}%;"></div></div>
    {:else}
      {#if error}
        <p class="err">{error}</p>
      {:else if report}
        <p class="done">
          Added {report.added.length} {report.added.length === 1 ? 'book' : 'books'}{report.skipped.length ? `, ${report.skipped.length} skipped` : ''}.
        </p>
        {#if report.skipped.length}
          <ul class="preview">
            {#each report.skipped.slice(0, 200) as s}
              <li class="bad"><span class="t">{s.file}</span><span class="f">{s.reason}</span></li>
            {/each}
          </ul>
        {/if}
        {#if report.notes.length}
          <p class="note">Added, but with something left out:</p>
          <ul class="preview">
            {#each report.notes.slice(0, 200) as n}
              <li><span class="t">{n.file}</span><span class="f">{n.reason}</span></li>
            {/each}
          </ul>
        {/if}
      {/if}
      <div class="foot">
        <div style="flex: 1;"></div>
        <button type="button" class="zen-btn primary" onclick={close}>Done</button>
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
h2 { margin: 0; font-family: var(--zen-font-serif); font-weight: 400; font-size: 22px; }
.note { margin: 8px 0; font-size: 13px; color: var(--zen-text-muted); }
.done { margin: 4px 0; font-size: 15px; }
ul.preview { list-style: none; margin: 0; padding: 0; min-height: 0; overflow-y: auto; border-top: 1px solid var(--zen-border); }
.preview li { display: flex; gap: 12px; justify-content: space-between; padding: 5px 0; font-size: 12px; border-bottom: 1px solid var(--zen-border); }
.preview .t { flex: none; max-width: 40%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.preview .f { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--zen-text-muted); }
.preview li.bad .f { color: var(--zen-red); }
.err { margin: 0; font-size: 13px; color: var(--zen-red); }
.foot { display: flex; align-items: center; gap: 10px; }
.primary { height: 34px; padding: 0 18px; border-radius: 2px; background: var(--zen-red); color: #fff; font-size: 13px; font-weight: 500; }
.bar { height: 4px; background: var(--zen-border); border-radius: 2px; overflow: hidden; }
.fill { height: 100%; background: var(--zen-red); }
</style>
