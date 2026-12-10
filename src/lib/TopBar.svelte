<script>
import { getCurrentWindow } from '@tauri-apps/api/window';
import Combobox from './Combobox.svelte';

// Without a title this is the library's bar. A reader window passes the book's title,
// shown in place of the name, with the same slim bar and window controls.
/** @type {{ title?: string | null, searchValue?: string, onSearch?: (term: string) => void, suggest?: (fragment: string, text: string) => { text: string, hint?: string }[], onSearchFocus?: () => void }} */
let { title = null, searchValue = $bindable(''), onSearch, suggest = () => [], onSearchFocus } = $props();

const appWindow = getCurrentWindow();

function minimize() { appWindow.minimize(); }
function toggleMaximize() { appWindow.toggleMaximize(); }
function close() { appWindow.close(); }

// The library's bar holds the search box. The term goes out after a short pause, so typing
// does not start a new search on every key.
let debounceHandle;
function handleInput() {
  clearTimeout(debounceHandle);
  debounceHandle = setTimeout(() => onSearch?.(searchValue), 250);
}

// Enter, or picking a suggestion, searches at once instead of waiting for the pause.
function searchNow() {
  clearTimeout(debounceHandle);
  onSearch?.(searchValue);
}
</script>

<div class="topbar" class:reader={title != null}>
  {#if title != null}
    <div class="book-title" data-tauri-drag-region><span data-tauri-drag-region>{title}</span></div>
  {:else}
    <div id="brand-name" class="brand" data-tauri-drag-region>Pandora</div>
  {/if}
  {#if title == null && onSearch}
    <div class="search">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="var(--zen-text-faint)" stroke-width="2" aria-hidden="true">
        <circle cx="11" cy="11" r="7" /><line x1="21" y1="21" x2="16.65" y2="16.65" />
      </svg>
      <label for="lib-search" class="sr-only">Search library</label>
      <Combobox id="lib-search" bare bind:value={searchValue} source={suggest} minLength={2} oninput={handleInput} onfocus={onSearchFocus} onpick={searchNow} onenter={searchNow} placeholder="Search title, author, tag…" />
    </div>
  {/if}
  <div class="topbar-right" data-tauri-drag-region>
    <div role="group" aria-label="Window controls" class="winctrls">
      <button class="zen-btn" aria-label="Minimize window" onclick={minimize}>
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <line x1="5" y1="19" x2="19" y2="19" />
        </svg>
      </button>
      <span class="sep" aria-hidden="true"></span>
      <button class="zen-btn" aria-label="Restore window" onclick={toggleMaximize}>
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <rect x="5" y="5" width="14" height="14" rx="2" />
        </svg>
      </button>
      <span class="sep" aria-hidden="true"></span>
      <button class="zen-btn close" aria-label="Close window" onclick={close}>
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <line x1="5" y1="5" x2="19" y2="19" /><line x1="19" y1="5" x2="5" y2="19" />
        </svg>
      </button>
    </div>
  </div>
</div>

<style>
#brand-name{
  font-weight:400;
  font-size:11px;
  transform: scaleY(2.23);
}
.topbar {
  position: relative;
  height: 32px; flex: none; display: flex; background: var(--zen-bg);
  cursor: default;
  user-select: none;
}
.brand {
  width: 248px; box-sizing: border-box; flex: none;
  display: flex; align-items: center; padding: 0 20px;
  font-family: var(--zen-font-serif); font-weight: 600; font-size: 20px;
  letter-spacing: -0.01em;
}
.book-title {
  flex: 1; min-width: 0;
  display: flex; align-items: center; padding: 0 12px;
  font-family: var(--zen-font-serif); font-weight: 400; font-size: 14px;
}
.book-title span {
  overflow: hidden; white-space: nowrap; text-overflow: ellipsis;
  transform: scaleY(1.15);
}
.topbar-right { flex: 1; display: flex; align-items: center; justify-content: flex-end; gap: 20px; padding: 0 20px; }
.reader .topbar-right { flex: none; padding: 0 6px; }
.search {
  position: absolute; left: 50%; top: 4px; z-index: 20; transform: translateX(-50%);
  width: 360px; max-width: calc(100% - 440px); box-sizing: border-box; height: 24px;
  display: flex; align-items: center;
  background: var(--zen-panel); border: 1px solid var(--zen-border); border-radius: 2px;
  padding: 0 10px;
}
.search svg { flex: none; margin-right: 8px; }
.search :global(.cb-box) { position: static; flex: 1; }
.sr-only {
  position: absolute; width: 1px; height: 1px;
  overflow: hidden; clip: rect(0 0 0 0);
}
.winctrls { display: flex; background: var(--zen-panel); border: 1px solid var(--zen-border); border-radius: 2px; overflow: hidden; }

.winctrls button { position: relative; width: 28px; height: 22px; display: flex; align-items: center; justify-content: center; color: var(--zen-text-secondary); }
.winctrls svg { width: 13px; height: 13px; }
.reader .winctrls button { color: var(--zen-red); }
.winctrls button:hover { background: var(--zen-pill-bg); }
.winctrls button.close:hover { background: var(--zen-red); color: #FFFFFF; }
/* The dividers are elements of their own between the buttons, so a hovered button's
colour never reaches them. */
.sep {
  flex: none; width: 1px; align-self: stretch;
  display: flex; align-items: center;
}
.sep::before {
  content: "";
  width: 0; height: 60%;
  border-left: 1px solid var(--zen-border);
}
</style>
