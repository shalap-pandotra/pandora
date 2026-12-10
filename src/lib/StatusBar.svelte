<script>
let { libraryName = '', bookCount = 0, notice='', sortedBy='Title'} = $props();
</script>

<div class="statusbar">
  <span>{libraryName} — {bookCount} books</span>
  <span aria-hidden="true">·</span>
  <span>Sorted by {sortedBy}</span>
  {#if notice}
    <span aria-hidden="true">·</span>
    <span class="notice" title={notice}>{notice}</span>
  {/if}
  <div style="flex-grow: 1;"></div>
</div>

<style>
.statusbar {
  height: 30px; flex: none; display: flex; align-items: center; gap: 18px;
  padding: 0 16px; background: var(--zen-bg); border-top: 1px solid var(--zen-border);
  font-size: 11px; color: var(--zen-text-faint);
}
.notice { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--zen-red); }
</style>
