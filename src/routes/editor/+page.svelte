<script>
import '../../lib/theme.css';
import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { onMount, tick } from 'svelte';
import TopBar from '../../lib/TopBar.svelte';
import TocEditor from '../../lib/TocEditor.svelte';
import { blockMenus } from '../../lib/pagePolish.js';
import { open as openFileDialog } from '@tauri-apps/plugin-dialog';
import { EditorView, basicSetup } from 'codemirror';
import { EditorState } from '@codemirror/state';
import { keymap } from '@codemirror/view';
import { indentWithTab } from '@codemirror/commands';
import { html } from '@codemirror/lang-html';
import { css } from '@codemirror/lang-css';
import { xml } from '@codemirror/lang-xml';
import { HighlightStyle, syntaxHighlighting } from '@codemirror/language';
import { tags } from '@lezer/highlight';

const appWindow = getCurrentWindow();

/** @typedef {{ name: string, size: number, kind: string, editable: boolean, spine: number | null }} Entry */

let title = $state('');
/** @type {Entry[]} */
let entries = $state([]);
let loadError = $state('');
/** The file open in the editor. */
let current = $state('');
/** Files open as tabs above the editor, in the order they were opened. */
let tabs = $state(/** @type {string[]} */ ([]));
/** The page the preview shows. A stylesheet being edited leaves the last page showing. */
let previewName = $state('');
/** Files changed since the last save, by name. */
let changed = $state(/** @type {Record<string, boolean>} */ ({}));
let saving = $state(false);
let status = $state('');
let statusIsError = $state(false);
let previewError = $state('');
let closing = $state(false);
/** @type {HTMLDivElement | undefined} */
let confirmEl = $state();
// The question takes the focus, so Enter answers it and Tab moves between its buttons.
$effect(() => {
  if (closing) confirmEl?.querySelector('button')?.focus();
});
/** The cover dialog's view of the book's cover, while the dialog is open. */
/** @type {{ image: string | null, page: string | null, library_cover: boolean } | null} */
let cover = $state(null);
let coverBusy = $state(false);
let coverError = $state('');
/** The OPF's path, which can't be renamed or deleted. */
let opfPath = '';
/** A small menu at the pointer: the file list's right-click menu, or its add menu. */
/** @type {{ x: number, y: number, items: { label: string, action: () => void, disabled?: boolean }[] } | null} */
let menu = $state(null);
/** The file being renamed in the file list, and the name typed so far. */
let renaming = $state('');
let renameValue = $state('');
/** The file waiting on the delete question, and the files that link to it. */
/** @type {{ name: string, links: string[] } | null} */
let deleting = $state(null);
let fileBusy = $state(false);
/** Whether the TOC editor is showing in place of the code. */
let tocOpen = $state(false);
let fileError = $state('');

/** @type {HTMLDivElement | undefined} */
let codeEl = $state();
/** @type {HTMLIFrameElement | undefined} */
let frame = $state();
/** @type {EditorView | undefined} */
let view;
/** Each opened file's editor state, so switching files keeps undo history and the cursor. */
const states = new Map();
/** Each opened file's text as it is in the saved book. */
const originals = new Map();
/** Waiting sends of changed text to the backend, by file. */
const stageTimers = new Map();
let previewTimer;
let renderSeq = 0;
/** Where to scroll the preview once the page it was asked for has loaded. */
let pendingFragment = '';

let changedCount = $derived(Object.values(changed).filter(Boolean).length);

$effect(() => {
  if (!current) return;
  tick().then(() => document.querySelector('.tab.on')?.scrollIntoView({ block: 'nearest', inline: 'nearest' }));
});

const GROUPS = [
  { label: 'Text', test: (/** @type {Entry} */ e) => e.kind === 'text' },
  { label: 'Styles', test: (/** @type {Entry} */ e) => e.kind === 'style' },
  { label: 'Images', test: (/** @type {Entry} */ e) => e.kind === 'image' },
  { label: 'Fonts', test: (/** @type {Entry} */ e) => e.kind === 'font' },
  { label: 'Other', test: (/** @type {Entry} */ e) => e.kind === 'meta' || e.kind === 'other' },
];

/** Pages in reading order first, then the rest by name. */
function ordered(/** @type {Entry[]} */ list) {
  return [...list].sort((a, b) => {
    if (a.spine != null && b.spine != null) return a.spine - b.spine;
    if (a.spine != null) return -1;
    if (b.spine != null) return 1;
    return a.name.localeCompare(b.name);
  });
}

let groups = $derived(GROUPS.map((g) => ({ label: g.label, items: ordered(entries.filter(g.test)) })).filter((g) => g.items.length));

const baseName = (/** @type {string} */ name) => name.split('/').pop() ?? name;
const dirOf = (/** @type {string} */ name) => (name.includes('/') ? name.slice(0, name.lastIndexOf('/') + 1) : '');
const entryOf = (/** @type {string} */ name) => entries.find((e) => e.name === name);
/**
 * The preview's address for a file in the book, with changes not yet saved. Each part of the path
 * is encoded on its own and the slashes kept, so links inside a page resolve against its folder.
 */
const urlOf = (/** @type {string} */ name) =>
  convertFileSrc('', 'bookedit') + [appWindow.label, ...name.split('/')].map(encodeURIComponent).join('/');

// ---- Editor

const highlight = HighlightStyle.define([
  { tag: [tags.tagName, tags.angleBracket], color: '#A5011F' },
  { tag: tags.attributeName, color: '#8A5A12' },
  { tag: [tags.attributeValue, tags.string], color: '#2F6B4F' },
  { tag: tags.comment, color: '#8D8A80', fontStyle: 'italic' },
  { tag: [tags.propertyName, tags.keyword], color: '#2E5A8C' },
  { tag: [tags.number, tags.unit, tags.color], color: '#8A4B08' },
  { tag: [tags.className, tags.labelName], color: '#6A3E8E' },
  { tag: tags.processingInstruction, color: '#8D8A80' },
]);

const look = EditorView.theme({
  '&': { height: '100%', fontSize: '13px', color: 'var(--zen-ink)', backgroundColor: 'var(--zen-panel)' },
  '.cm-scroller': { fontFamily: "'Cascadia Mono', Consolas, 'Courier New', monospace", lineHeight: '1.6' },
  '.cm-content': { caretColor: 'var(--zen-ink)' },
  '&.cm-focused': { outline: 'none' },
  '.cm-gutters': { backgroundColor: 'var(--zen-panel)', color: 'var(--zen-count)', border: 'none', borderRight: '1px solid var(--zen-border)' },
  // See-through, so a selection on the current line still shows under it.
  '.cm-activeLine': { backgroundColor: 'rgba(28, 27, 24, 0.035)' },
  '.cm-activeLineGutter': { backgroundColor: 'rgba(28, 27, 24, 0.05)', color: 'var(--zen-text-muted)' },
  '.cm-selectionBackground': { backgroundColor: 'rgba(228, 2, 43, 0.12)' },
  '&.cm-focused .cm-selectionBackground': { backgroundColor: 'rgba(228, 2, 43, 0.2)' },
  '.cm-selectionMatch': { backgroundColor: 'rgba(228, 2, 43, 0.08)' },
  '.cm-cursor': { borderLeftColor: 'var(--zen-ink)' },
  '.cm-matchingBracket': { backgroundColor: '#EDE7D8', outline: 'none' },
  '.cm-searchMatch': { backgroundColor: '#F6E7A8' },
  '.cm-searchMatch.cm-searchMatch-selected': { backgroundColor: '#EDC95A' },
  '.cm-panels': { backgroundColor: 'var(--zen-bg)', color: 'var(--zen-ink)', fontFamily: 'var(--zen-font-sans)', fontSize: '12px' },
  '.cm-panels.cm-panels-bottom': { borderTop: '1px solid var(--zen-border)' },
  '.cm-textfield': { border: '1px solid var(--zen-border)', borderRadius: '2px', backgroundColor: 'var(--zen-panel)' },
  '.cm-button': { backgroundImage: 'none', backgroundColor: 'var(--zen-panel)', border: '1px solid var(--zen-border)', borderRadius: '2px' },
  '.cm-tooltip': { border: '1px solid var(--zen-border)', backgroundColor: 'var(--zen-panel)' },
});

function languageFor(/** @type {string} */ name) {
  const ext = name.toLowerCase().split('.').pop();
  if (ext === 'css') return css();
  if (ext === 'xhtml' || ext === 'html' || ext === 'htm') return html({ matchClosingTags: true, autoCloseTags: true });
  if (ext === 'txt') return [];
  return xml();
}

function makeState(/** @type {string} */ name, /** @type {string} */ text) {
  return EditorState.create({
    doc: text,
    extensions: [
      basicSetup,
      keymap.of([indentWithTab]),
      EditorView.lineWrapping,
      languageFor(name),
      syntaxHighlighting(highlight),
      look,
      EditorView.updateListener.of((u) => {
        if (u.docChanged) edited(name, u.state.doc.toString());
      }),
    ],
  });
}

/**
 * Reads a file into the editor: its text as the editor has it, and as the saved book has it,
 * which is what says whether it has unsaved changes.
 */
async function loadState(/** @type {string} */ name) {
  const [text, saved] = /** @type {[string, string]} */ (
    await Promise.all([invoke('editor_read', { name }), invoke('editor_saved', { name })])
  );
  originals.set(name, saved);
  states.set(name, makeState(name, text));
  if (text !== saved) changed[name] = true;
}

/** Opens a file: text in the editor, and a page or picture in the preview. */
async function openFile(/** @type {string} */ name, fragment = '') {
  const entry = entryOf(name);
  if (!entry) return;
  fileError = '';
  if (view && current && states.has(current)) states.set(current, view.state);
  current = name;
  if (!tabs.includes(name)) tabs.push(name);
  if (entry.editable) {
    if (!states.has(name)) {
      try {
        await loadState(name);
      } catch (e) {
        fileError = String(e);
        return;
      }
    }
    if (current !== name) return;
    if (!view) view = new EditorView({ parent: /** @type {HTMLDivElement} */ (codeEl) });
    view.setState(states.get(name));
  }
  if (entry.kind === 'text' || entry.kind === 'image') {
    pendingFragment = fragment;
    previewName = name;
    renderPreview();
  }
}

/**
 * Closes a file's tab. Changes not yet saved are kept, so the file still counts as changed and
 * shows them when it is opened again.
 */
function closeTab(/** @type {string} */ name) {
  const at = tabs.indexOf(name);
  if (at < 0) return;
  if (name === current && view && states.has(name)) states.set(name, view.state);
  tabs.splice(at, 1);
  if (name !== current) return;
  const next = tabs[Math.min(at, tabs.length - 1)];
  if (next) openFile(next);
  else current = '';
}

/** Moves the editor's cursor to a place in the open file, and shows it. */
function goTo(/** @type {number} */ offset) {
  if (!view) return;
  const at = Math.min(offset, view.state.doc.length);
  view.dispatch({ selection: { anchor: at }, effects: EditorView.scrollIntoView(at, { y: 'center' }) });
  view.focus();
}

function edited(/** @type {string} */ name, /** @type {string} */ text) {
  changed[name] = text !== originals.get(name);
  status = '';
  clearTimeout(stageTimers.get(name));
  stageTimers.set(name, setTimeout(() => stage(name), 250));
}

/** Sends a file's text to the backend, which keeps it for the preview and the next save. */
function stage(/** @type {string} */ name) {
  clearTimeout(stageTimers.get(name));
  stageTimers.delete(name);
  const state = name === current && view ? view.state : states.get(name);
  if (!state) return Promise.resolve();
  return invoke('editor_stage', { name, text: state.doc.toString() })
    .then(() => {
      // A page shows its own text straight away. A stylesheet or picture shows once it is staged.
      if (name !== previewName) refreshPreviewSoon(0);
      else refreshPreviewSoon(150);
    })
    .catch((e) => {
      status = String(e);
      statusIsError = true;
    });
}

function textOf(/** @type {string} */ name) {
  const state = name === current && view ? view.state : states.get(name);
  return state ? state.doc.toString() : null;
}

// ---- Tidying

/** Replaces a file's whole text as one edit, so Ctrl+Z undoes it like any other. */
function replaceText(/** @type {string} */ name, /** @type {string} */ text) {
  if (name === current && view) {
    view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text }, selection: { anchor: 0 } });
    return;
  }
  const state = states.get(name);
  if (!state) return;
  states.set(name, state.update({ changes: { from: 0, to: state.doc.length, insert: text }, selection: { anchor: 0 } }).state);
  edited(name, text);
}

async function beautifyFile() {
  const name = current;
  if (!view || !entryOf(name)?.editable) return;
  const text = view.state.doc.toString();
  try {
    const tidy = /** @type {string | null} */ (await invoke('editor_beautify', { name, text }));
    // Typing that happened meanwhile is never thrown away.
    if (current !== name || view.state.doc.toString() !== text) return;
    if (tidy == null) {
      status = 'Already tidy, or could not be tidied safely';
    } else {
      replaceText(name, tidy);
      status = 'Beautified';
    }
    statusIsError = false;
  } catch (e) {
    status = String(e);
    statusIsError = true;
  }
}

async function beautifyAll() {
  try {
    // The backend tidies what it has, so everything typed so far goes to it first.
    await Promise.all([...stageTimers.keys()].map((name) => stage(name)));
    if (view && current && states.has(current)) states.set(current, view.state);
    const tidied = /** @type {[string, string][]} */ (await invoke('editor_beautify_all'));
    for (const [name, text] of tidied) {
      if (!states.has(name)) {
        const original = /** @type {string} */ (await invoke('editor_read', { name }));
        originals.set(name, original);
        states.set(name, makeState(name, original));
      }
      replaceText(name, text);
    }
    status = tidied.length ? `Beautified ${tidied.length} ${tidied.length === 1 ? 'file' : 'files'}` : 'Every file is already tidy';
    statusIsError = false;
  } catch (e) {
    status = String(e);
    statusIsError = true;
  }
}

// ---- TOC

/** Sends everything typed so far to the backend, which reads the book from what it has. */
function flushStages() {
  return Promise.all([...stageTimers.keys()].map((name) => stage(name)));
}

async function toggleToc() {
  if (tocOpen) {
    tocOpen = false;
    return;
  }
  await flushStages();
  if (view && current && states.has(current)) states.set(current, view.state);
  tocOpen = true;
}

/** Shows a TOC entry's target in the preview, without opening its file in the editor. */
function previewTarget(/** @type {string} */ target) {
  const [name, fragment = ''] = target.split('#');
  if (!entryOf(name)) return;
  pendingFragment = fragment;
  previewName = name;
  renderPreview();
}

/** Puts a tool's changed files into the editor as edits, opening the ones not opened yet. */
async function applyEdits(/** @type {[string, string][]} */ changes) {
  for (const [name, text] of changes) {
    if (!states.has(name)) await loadState(name);
    replaceText(name, text);
  }
}

/** Writes a TOC into the book's files as edits: the NCX, the nav, and pages that need an id. */
async function applyToc(/** @type {any[]} */ entries) {
  try {
    await flushStages();
    const changes = /** @type {[string, string][]} */ (await invoke('editor_toc_apply', { entries }));
    await applyEdits(changes);
    status = `TOC applied to ${changes.length} ${changes.length === 1 ? 'file' : 'files'}`;
    statusIsError = false;
    return true;
  } catch (e) {
    status = String(e);
    statusIsError = true;
    return false;
  }
}

// ---- Cover

async function openCover() {
  coverError = '';
  try {
    await flushStages();
    cover = /** @type {any} */ (await invoke('editor_cover'));
  } catch (e) {
    status = String(e);
    statusIsError = true;
  }
}

/**
 * Gives the book a cover: the library's picture, one chosen from disk, or the one it has, with a
 * cover page showing it first in the book. New files appear in the file list; changed text files
 * go in as edits, so nothing is written until the book is saved.
 */
async function setCover(/** @type {'library' | 'file' | 'current'} */ source) {
  let path = null;
  if (source === 'file') {
    path = await openFileDialog({ multiple: false, directory: false, filters: [{ name: 'Pictures', extensions: ['jpg', 'jpeg', 'png', 'webp', 'gif', 'bmp'] }] });
    if (!path) return;
  }
  coverBusy = true;
  coverError = '';
  try {
    await flushStages();
    const changes = /** @type {[string, string][]} */ (await invoke('editor_cover_apply', { source, path }));
    const book = /** @type {any} */ (await invoke('editor_load'));
    entries = book.entries;
    await applyEdits(changes);
    const page = changes.map(([name]) => name).find((name) => entryOf(name)?.kind === 'text');
    if (page) previewTarget(page);
    status = 'Cover set. Save the book to keep it.';
    statusIsError = false;
    cover = null;
  } catch (e) {
    coverError = String(e);
  } finally {
    coverBusy = false;
  }
}

// ---- File management

/** Files that hold the book together, which can't be renamed or deleted. */
const isProtected = (/** @type {string} */ name) => name === 'mimetype' || name.startsWith('META-INF/') || name === opfPath;

function fileMenu(/** @type {MouseEvent} */ e, /** @type {string} */ name) {
  e.preventDefault();
  const locked = isProtected(name);
  menu = {
    x: e.clientX,
    y: e.clientY,
    items: [
      { label: 'Rename', action: () => startRename(name), disabled: locked },
      { label: 'Delete', action: () => askDelete(name), disabled: locked },
    ],
  };
}

function addMenu(/** @type {MouseEvent} */ e) {
  const box = /** @type {HTMLElement} */ (e.currentTarget).getBoundingClientRect();
  menu = {
    x: box.left,
    y: box.bottom + 4,
    items: [
      { label: 'New page', action: () => addFile('page') },
      { label: 'New stylesheet', action: () => addFile('style') },
      { label: 'Add files from disk…', action: () => addFile('file') },
    ],
  };
}

function runMenu(/** @type {() => void} */ action) {
  menu = null;
  action();
}

async function startRename(/** @type {string} */ name) {
  renaming = name;
  renameValue = baseName(name);
  await tick();
  const input = /** @type {HTMLInputElement | null} */ (document.querySelector('.rename'));
  input?.focus();
  // The name is selected without its extension, which has to stay.
  const dot = renameValue.lastIndexOf('.');
  input?.setSelectionRange(0, dot > 0 ? dot : renameValue.length);
}

async function commitRename() {
  const name = renaming;
  if (!name) return;
  if (renameValue.trim() === baseName(name)) {
    renaming = '';
    return;
  }
  fileBusy = true;
  try {
    await flushStages();
    const result = /** @type {any} */ (await invoke('editor_file_rename', { name, newName: renameValue.trim() }));
    renaming = '';
    await afterFileChange(result, { renamed: [name, result.path] });
    status = `Renamed to ${baseName(result.path)}. Links to it were updated.`;
    statusIsError = false;
  } catch (e) {
    status = String(e);
    statusIsError = true;
  } finally {
    fileBusy = false;
  }
}

async function askDelete(/** @type {string} */ name) {
  try {
    await flushStages();
    const links = /** @type {string[]} */ (await invoke('editor_file_links', { name }));
    deleting = { name, links };
  } catch (e) {
    status = String(e);
    statusIsError = true;
  }
}

async function confirmDelete() {
  if (!deleting) return;
  const { name } = deleting;
  fileBusy = true;
  try {
    const result = /** @type {any} */ (await invoke('editor_file_delete', { name }));
    deleting = null;
    await afterFileChange(result, { deleted: name });
    status = `Deleted ${baseName(name)}.`;
    statusIsError = false;
  } catch (e) {
    status = String(e);
    statusIsError = true;
  } finally {
    fileBusy = false;
  }
}

/** Adds a blank page (after the page shown), an empty stylesheet, or files from disk. */
async function addFile(/** @type {'page' | 'style' | 'file'} */ kind) {
  /** @type {(string | null)[]} */
  let paths = [null];
  if (kind === 'file') {
    const chosen = await openFileDialog({ multiple: true, directory: false });
    if (!chosen) return;
    paths = Array.isArray(chosen) ? chosen : [chosen];
  }
  fileBusy = true;
  try {
    await flushStages();
    const after = entryOf(previewName)?.spine != null ? previewName : null;
    /** @type {any} */
    let last = null;
    for (const path of paths) {
      last = await invoke('editor_file_add', { kind, path, after });
      await afterFileChange(last, {});
    }
    if (last) {
      changed[last.path] = true;
      openFile(last.path);
      status = paths.length > 1 ? `Added ${paths.length} files.` : `Added ${baseName(last.path)}.`;
      statusIsError = false;
    }
  } catch (e) {
    status = String(e);
    statusIsError = true;
  } finally {
    fileBusy = false;
  }
}

/** Forgets everything the editor held for a file that is gone or has a new name. */
function forgetFile(/** @type {string} */ name) {
  clearTimeout(stageTimers.get(name));
  stageTimers.delete(name);
  states.delete(name);
  originals.delete(name);
  delete changed[name];
}

/**
 * Brings the editor up to date after a file was added, renamed or deleted: the file list, the
 * tabs, the preview, and the other files the operation changed. Those were changed in the book
 * already; files open in the editor also get the change as an edit, and the rest are marked.
 */
async function afterFileChange(/** @type {any} */ result, /** @type {{ renamed?: string[], deleted?: string }} */ op) {
  let reopen = '';
  if (op.renamed) {
    const [old, moved] = op.renamed;
    const at = tabs.indexOf(old);
    if (current === old) {
      reopen = moved;
      current = '';
    }
    forgetFile(old);
    if (at >= 0) tabs[at] = moved;
    changed[moved] = true;
    if (previewName === old) previewName = moved;
  }
  if (op.deleted) {
    const gone = op.deleted;
    if (tabs.includes(gone)) closeTab(gone);
    forgetFile(gone);
    if (previewName === gone) {
      previewName = '';
      if (frame) frame.srcdoc = '';
    }
  }
  const book = /** @type {any} */ (await invoke('editor_load'));
  entries = book.entries;
  for (const [name, text] of result.changes) {
    if (op.renamed && name === op.renamed[1]) continue;
    if (states.has(name)) replaceText(name, text);
    else changed[name] = true;
  }
  if (reopen) await openFile(reopen);
  else if (previewName) renderPreview();
}

// ---- Saving

async function save() {
  if (saving || !changedCount) return;
  saving = true;
  status = 'Saving…';
  statusIsError = false;
  try {
    // Everything typed so far goes to the backend before the file is written.
    await Promise.all([...stageTimers.keys()].map((name) => stage(name)));
    await invoke('editor_save');
    for (const name of Object.keys(changed)) {
      const text = textOf(name);
      if (text != null) originals.set(name, text);
    }
    changed = {};
    status = 'Saved';
    statusIsError = false;
    return true;
  } catch (e) {
    status = `Not saved: ${e}`;
    statusIsError = true;
    return false;
  } finally {
    saving = false;
  }
}

async function saveAndClose() {
  if (await save()) appWindow.destroy();
}

// ---- Preview

function refreshPreviewSoon(/** @type {number} */ wait) {
  clearTimeout(previewTimer);
  previewTimer = setTimeout(renderPreview, wait);
}

/** Where each element's start tag is in the page's text, written onto the element for the preview. */
const SOURCE_ATTR = 'data-pandora-src';

/**
 * The page's text with every start tag marked with where it begins, so a click in the preview can
 * find its place in the editor. Comments, CDATA and the insides of scripts and styles are skipped.
 */
function markSource(/** @type {string} */ text) {
  let out = '';
  let from = 0;
  let i = 0;
  while ((i = text.indexOf('<', i)) >= 0) {
    if (text.startsWith('<!--', i)) {
      const end = text.indexOf('-->', i + 4);
      i = end < 0 ? text.length : end + 3;
      continue;
    }
    if (text.startsWith('<![CDATA[', i)) {
      const end = text.indexOf(']]>', i + 9);
      i = end < 0 ? text.length : end + 3;
      continue;
    }
    const name = /^<([A-Za-z][\w:.-]*)/.exec(text.slice(i, i + 64));
    if (!name) {
      i += 1;
      continue;
    }
    const after = i + name[0].length;
    out += `${text.slice(from, after)} ${SOURCE_ATTR}="${i}"`;
    from = after;
    i = after;
    const local = name[1].toLowerCase().split(':').pop();
    if (local === 'script' || local === 'style') {
      const end = text.toLowerCase().indexOf(`</${name[1].toLowerCase()}`, i);
      i = end < 0 ? text.length : end;
    }
  }
  return out + text.slice(from);
}

/**
 * Shows the page in the preview. The page is parsed here first: XHTML has to be well formed, so
 * a half-typed tag leaves the last good preview up with the error under it, instead of an error
 * page. It is then written out as plain HTML for the frame, with its links pointing into the book.
 */
async function renderPreview() {
  const name = previewName;
  const entry = entryOf(name);
  if (!frame || !entry) return;
  const seq = ++renderSeq;
  if (entry.kind === 'image') {
    previewError = '';
    frame.srcdoc = `<!doctype html><html><body style="margin:0;display:grid;place-items:center;min-height:100vh;background:#F0F0EC"><img style="max-width:100%;max-height:100vh" src="${urlOf(name)}?v=${seq}"></body></html>`;
    return;
  }
  let text = textOf(name);
  if (text == null) {
    try {
      text = /** @type {string} */ (await invoke('editor_read', { name }));
    } catch (e) {
      previewError = String(e);
      return;
    }
  }
  if (seq !== renderSeq) return;
  const asXml = name.toLowerCase().endsWith('.xhtml') || /^\s*<\?xml/.test(text);
  const marked = markSource(text);
  let doc = new DOMParser().parseFromString(marked, asXml ? 'application/xhtml+xml' : 'text/html');
  const broken = doc.querySelector('parsererror');
  if (broken) {
    previewError = (broken.textContent ?? 'The page is not well formed').split('\n').find((l) => l.trim()) ?? '';
    return;
  }
  // A page without the XHTML namespace is not HTML to an XML parser, so it is read as HTML.
  if (!doc.body) doc = new DOMParser().parseFromString(marked, 'text/html');
  previewError = '';

  const out = document.implementation.createHTMLDocument('');
  const base = out.createElement('base');
  base.href = urlOf(dirOf(name));
  out.head.append(base);
  for (const node of [...(doc.head?.childNodes ?? [])]) out.head.append(out.importNode(node, true));
  out.body.replaceWith(out.importNode(/** @type {HTMLElement} */ (doc.body), true));
  for (const attr of [...doc.documentElement.attributes]) {
    if (!attr.name.startsWith('xmlns')) out.documentElement.setAttribute(attr.name, attr.value);
  }
  for (const el of out.querySelectorAll('script')) el.remove();
  // Each render asks for the stylesheets again, so a change to one shows.
  for (const link of out.querySelectorAll('link[href]')) {
    const href = link.getAttribute('href') ?? '';
    link.setAttribute('href', `${new URL(href, base.href)}?v=${seq}`);
  }

  const sameP = frame.dataset.page === name;
  let scroll = 0;
  try {
    scroll = sameP ? (frame.contentWindow?.scrollY ?? 0) : 0;
  } catch {}
  frame.dataset.page = name;
  frame.dataset.scroll = String(scroll);
  frame.srcdoc = `<!doctype html>${out.documentElement.outerHTML}`;
}

/**
 * Once a page is in the preview: keep its place. A link opens the file it points to in the editor;
 * any other click puts the editor's cursor on the clicked element's tag.
 */
function onFrameLoad() {
  const doc = frame?.contentDocument;
  const win = frame?.contentWindow;
  if (!doc || !win) return;
  blockMenus(doc);
  if (pendingFragment) {
    doc.getElementById(pendingFragment)?.scrollIntoView();
    pendingFragment = '';
  } else {
    win.scrollTo(0, Number(frame?.dataset.scroll ?? 0));
  }
  doc.addEventListener('click', (e) => {
    // The frame's elements come from its own window, so instanceof Element would not match them.
    const target = /** @type {any} */ (e.target);
    if (!target || typeof target.closest !== 'function') return;
    const a = target.closest('a[href]');
    if (!a) {
      if (!doc.getSelection()?.isCollapsed) return;
      const marked = target.closest(`[${SOURCE_ATTR}]`);
      const offset = Number(marked?.getAttribute(SOURCE_ATTR));
      if (!marked || !Number.isFinite(offset)) return;
      const page = previewName;
      if (page === current) goTo(offset);
      else openFile(page).then(() => current === page && goTo(offset));
      return;
    }
    e.preventDefault();
    const href = a.getAttribute('href') ?? '';
    if (/^[a-z][a-z0-9+.-]*:/i.test(href) && !href.startsWith(urlOf(''))) return;
    if (href.startsWith('#')) {
      doc.getElementById(decodeURIComponent(href.slice(1)))?.scrollIntoView();
      return;
    }
    const [path, fragment = ''] = href.split('#');
    const address = new URL(path, urlOf(dirOf(previewName))).href;
    const name = decodeURIComponent(address.slice(urlOf('').length).split('?')[0]);
    if (entryOf(name)) openFile(name, decodeURIComponent(fragment));
  });
}

// ---- Window

onMount(() => {
  invoke('editor_load')
    .then((/** @type {any} */ book) => {
      title = book.title;
      entries = book.entries;
      opfPath = book.opf ?? '';
      appWindow.setTitle(`Editing ${book.title}`).catch(() => {});
      const first = ordered(book.entries.filter((/** @type {Entry} */ e) => e.kind === 'text'))[0];
      if (first) openFile(first.name);
    })
    .catch((e) => (loadError = String(e)));

  const onKey = (/** @type {KeyboardEvent} */ e) => {
    if (e.ctrlKey && !e.altKey && e.code === 'KeyS') {
      e.preventDefault();
      save();
    } else if (e.ctrlKey && !e.altKey && !e.shiftKey && e.code === 'KeyW') {
      e.preventDefault();
      if (current) closeTab(current);
    } else if (e.key === 'Escape' && closing) {
      closing = false;
    } else if (e.key === 'Escape' && menu) {
      menu = null;
    } else if (e.key === 'Escape' && deleting && !fileBusy) {
      deleting = null;
    } else if (e.key === 'Escape' && cover && !coverBusy) {
      cover = null;
    } else if (e.key === 'Escape' && tocOpen) {
      tocOpen = false;
    }
  };
  window.addEventListener('keydown', onKey, true);

  /** @type {(() => void) | undefined} */
  let unlistenClose;
  appWindow
    .onCloseRequested((event) => {
      if (changedCount) {
        event.preventDefault();
        closing = true;
      }
    })
    .then((fn) => (unlistenClose = fn));

  return () => {
    window.removeEventListener('keydown', onKey, true);
    unlistenClose?.();
    view?.destroy();
  };
});
</script>

<div class="frame">
  <TopBar title={`${changedCount ? '• ' : ''}Editing ${title}`} />
  <!-- While the unsaved-changes question is up, nothing behind it can be reached, by mouse or Tab. -->
  <div class="toolbar" inert={closing || !!cover || !!deleting}>
    <button class="zen-btn tool" disabled={!changedCount || saving} onclick={save}>Save</button>
    <span class="hint">Ctrl+S</span>
    <span class="divider"></span>
    <button class="zen-btn tool" disabled={!entryOf(current)?.editable} onclick={beautifyFile}>Beautify file</button>
    <button class="zen-btn tool" disabled={!entries.length} onclick={beautifyAll}>Beautify all</button>
    <span class="divider"></span>
    <button class="zen-btn tool" class:active={tocOpen} disabled={!entries.length} onclick={toggleToc}>TOC</button>
    <button class="zen-btn tool" class:active={!!cover} disabled={!entries.length} onclick={openCover}>Cover</button>
    <span class="status" class:error={statusIsError}>{status || (changedCount ? `${changedCount} unsaved ${changedCount === 1 ? 'file' : 'files'}` : '')}</span>
    <span class="where">{current}</span>
  </div>
  {#if loadError}
    <div class="message">{loadError}</div>
  {:else}
    <div class="body" inert={closing || !!cover || !!deleting}>
      <nav class="files" aria-label="Files in the book">
        <div class="files-head">
          <span>Files</span>
          <button class="add" title="Add a file" aria-label="Add a file" disabled={fileBusy} onclick={addMenu}>+</button>
        </div>
        {#each groups as group}
          <h2>{group.label}</h2>
          {#each group.items as entry (entry.name)}
            {#if renaming === entry.name}
              <input
                class="rename"
                bind:value={renameValue}
                aria-label="New name for {baseName(entry.name)}"
                disabled={fileBusy}
                onkeydown={(e) => {
                  if (e.key === 'Enter') commitRename();
                  else if (e.key === 'Escape') {
                    e.stopPropagation();
                    renaming = '';
                  }
                }}
                onblur={() => renaming === entry.name && !fileBusy && commitRename()}
              />
            {:else}
              <button
                class="file"
                class:on={entry.name === current}
                class:muted={!entry.editable && entry.kind !== 'image'}
                title={entry.name}
                onclick={() => openFile(entry.name)}
                oncontextmenu={(e) => fileMenu(e, entry.name)}
                onkeydown={(e) => {
                  if (isProtected(entry.name)) return;
                  if (e.key === 'F2') startRename(entry.name);
                  else if (e.key === 'Delete') askDelete(entry.name);
                }}
              >
                <span class="file-name">{baseName(entry.name)}</span>
                {#if changed[entry.name]}<span class="dot" title="Not saved" aria-label="Not saved"></span>{/if}
              </button>
            {/if}
          {/each}
        {/each}
      </nav>
      <div class="code-pane">
        {#if tabs.length}
          <div
            class="tabs"
            role="tablist"
            aria-label="Open files"
            onwheel={(e) => {
              // An up or down scroll moves the tabs sideways.
              if (e.deltaY && !e.deltaX) {
                e.currentTarget.scrollLeft += e.deltaY;
                e.preventDefault();
              }
            }}
          >
            {#each tabs as name (name)}
              <div
                class="tab"
                class:on={name === current}
                role="tab"
                tabindex="0"
                aria-selected={name === current}
                title={name}
                onclick={() => openFile(name)}
                onkeydown={(e) => (e.key === 'Enter' || e.key === ' ') && openFile(name)}
                onauxclick={(e) => e.button === 1 && closeTab(name)}
              >
                <span class="tab-name">{baseName(name)}</span>
                {#if changed[name]}<span class="dot" title="Not saved" aria-label="Not saved"></span>{/if}
                <button class="close" aria-label="Close {baseName(name)}" onclick={(e) => { e.stopPropagation(); closeTab(name); }}>×</button>
              </div>
            {/each}
          </div>
        {/if}
        {#if tocOpen}
          <TocEditor page={previewName} onPreview={previewTarget} onApply={applyToc} onClose={() => (tocOpen = false)} />
        {/if}
        <div class="code-area">
          <div class="code" class:hidden={!current || !entryOf(current)?.editable || !!fileError} bind:this={codeEl}></div>
          {#if fileError}
            <div class="message">{fileError}</div>
          {:else if !current}
            <div class="message">Open a file from the list.</div>
          {:else if !entryOf(current)?.editable}
            <div class="message">{entryOf(current)?.kind === 'image' ? 'Pictures show in the preview.' : "This file can't be edited here."}</div>
          {/if}
        </div>
      </div>
      <div class="preview-pane">
        <iframe bind:this={frame} title="Preview" sandbox="allow-same-origin" onload={onFrameLoad}></iframe>
        {#if previewError}<div class="preview-error">{previewError}</div>{/if}
      </div>
    </div>
  {/if}
  {#if menu}
    <!-- A click anywhere else closes the menu. -->
    <div class="menu-catch" role="presentation" onclick={() => (menu = null)} oncontextmenu={(e) => { e.preventDefault(); menu = null; }}></div>
    <div class="menu" role="menu" style="left: {menu.x}px; top: {menu.y}px">
      {#each menu.items as item}
        <button role="menuitem" disabled={item.disabled} onclick={() => runMenu(item.action)}>{item.label}</button>
      {/each}
    </div>
  {/if}
  {#if deleting}
    <div class="backdrop" role="presentation">
      <div class="confirm" role="dialog" aria-modal="true" aria-label="Delete file">
        <p>Delete <strong>{baseName(deleting.name)}</strong>?</p>
        {#if deleting.links.length}
          <p class="delete-note">
            {deleting.links.length === 1 ? '1 file links' : `${deleting.links.length} files link`} to it, and
            {deleting.links.length === 1 ? 'that link' : 'those links'} will break:
            {deleting.links.slice(0, 6).map(baseName).join(', ')}{deleting.links.length > 6 ? ', …' : ''}.
          </p>
        {/if}
        <p class="delete-note">It comes out of the OPF and the TOC. Nothing is written until you save.</p>
        <div class="choices">
          <button class="zen-btn tool primary" disabled={fileBusy} onclick={confirmDelete}>Delete</button>
          <button class="zen-btn tool" disabled={fileBusy} onclick={() => (deleting = null)}>Cancel</button>
        </div>
      </div>
    </div>
  {/if}
  {#if cover}
    <div class="backdrop" role="presentation">
      <div class="confirm cover-dialog" role="dialog" aria-modal="true" aria-label="Cover">
        <h2>Cover</h2>
        <div class="cover-now">
          {#if cover.image}
            <img src={urlOf(cover.image)} alt="The book's cover" />
          {:else}
            <div class="no-cover">No cover image</div>
          {/if}
          <div class="cover-text">
            <p>{cover.image ? `Picture: ${baseName(cover.image)}` : 'This book has no cover picture yet.'}</p>
            <p>{cover.page ? `Cover page: ${baseName(cover.page)}` : 'This book has no cover page yet.'}</p>
            <p class="cover-note">Setting a cover gives the book a picture and a cover page showing it, first in the book. An old cover page is rewritten.</p>
          </div>
        </div>
        {#if coverError}<p class="cover-error">{coverError}</p>{/if}
        <div class="choices">
          {#if cover.library_cover}
            <button class="zen-btn tool primary" disabled={coverBusy} onclick={() => setCover('library')}>Use library cover</button>
          {/if}
          <button class="zen-btn tool" class:primary={!cover.library_cover} disabled={coverBusy} onclick={() => setCover('file')}>Choose picture…</button>
          {#if cover.image}
            <button class="zen-btn tool" disabled={coverBusy} onclick={() => setCover('current')}>Rebuild page from this picture</button>
          {/if}
          <button class="zen-btn tool" disabled={coverBusy} onclick={() => (cover = null)}>Cancel</button>
        </div>
      </div>
    </div>
  {/if}
  {#if closing}
    <div class="backdrop" role="presentation">
      <div class="confirm" role="dialog" aria-modal="true" aria-label="Unsaved changes" bind:this={confirmEl}>
        <p>{changedCount} {changedCount === 1 ? 'file has' : 'files have'} unsaved changes.</p>
        <div class="choices">
          <button class="zen-btn tool primary" onclick={saveAndClose} disabled={saving}>Save and close</button>
          <button class="zen-btn tool" onclick={() => appWindow.destroy()}>Close without saving</button>
          <button class="zen-btn tool" onclick={() => (closing = false)}>Cancel</button>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
:global(html), :global(body) { margin: 0; height: 100%; overflow: hidden; background: var(--zen-bg); }
.frame { width: 100vw; height: 100vh; display: flex; flex-direction: column; overflow: hidden; }
.toolbar {
  flex: none; display: flex; align-items: center; gap: 10px;
  height: 40px; padding: 0 12px; box-sizing: border-box;
  border-top: 1px solid var(--zen-border); border-bottom: 1px solid var(--zen-border);
  background: var(--zen-panel);
  font-family: var(--zen-font-sans); font-size: 12px;
}
.tool {
  height: 28px; padding: 0 12px; border-radius: 2px;
  border: 1px solid var(--zen-border); background: var(--zen-panel);
  font-size: 13px; color: var(--zen-text-secondary);
}
.tool:disabled { opacity: 0.4; cursor: default; }
.tool.active { background: #F7C7CE; border-color: #F7C7CE; color: var(--zen-red); }
.tool.primary { background: var(--zen-red); border-color: var(--zen-red); color: white; }
.hint { color: var(--zen-text-faint); }
.divider { width: 1px; height: 18px; margin: 0 4px; background: var(--zen-border); }
.status { color: var(--zen-text-muted); }
.status.error { color: var(--zen-red); }
.where { margin-left: auto; color: var(--zen-text-faint); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.body { flex: 1; min-height: 0; display: grid; grid-template-columns: 220px minmax(0, 1fr) minmax(0, 1fr); }
.files {
  overflow-y: auto; padding: 8px 0 16px;
  border-right: 1px solid var(--zen-border); background: var(--zen-bg);
  font-family: var(--zen-font-sans);
}
.files-head {
  display: flex; align-items: center; justify-content: space-between;
  margin: 2px 8px 0 14px; font-size: 12px; font-weight: 500; color: var(--zen-text-muted);
}
.add {
  width: 24px; height: 24px; padding: 0; border: none; border-radius: 2px; background: none;
  font-size: 18px; line-height: 1; color: var(--zen-text-muted); cursor: pointer;
}
.add:hover:not(:disabled) { background: rgba(27, 28, 30, 0.08); color: var(--zen-ink); }
.rename {
  display: block; width: calc(100% - 16px); margin: 1px 8px; height: 26px; padding: 0 6px; box-sizing: border-box;
  border: 1px solid var(--zen-red); border-radius: 2px; background: var(--zen-panel);
  font-family: var(--zen-font-sans); font-size: 13px; color: var(--zen-ink); outline: none;
}
.menu-catch { position: fixed; inset: 0; z-index: 20; }
.menu {
  position: fixed; z-index: 21; min-width: 170px; padding: 4px 0;
  background: var(--zen-panel); border: 1px solid var(--zen-border); border-radius: 2px;
  box-shadow: 0 8px 24px rgba(27, 28, 30, 0.16); font-family: var(--zen-font-sans);
}
.menu button {
  display: block; width: 100%; padding: 7px 14px; border: none; background: none; text-align: left;
  font-family: var(--zen-font-sans); font-size: 13px; color: var(--zen-ink); cursor: pointer;
}
.menu button:hover:not(:disabled) { background: #F7C7CE; color: var(--zen-red); }
.menu button:disabled { color: var(--zen-text-faint); cursor: default; }
.confirm .delete-note { font-size: 13px; color: var(--zen-text-secondary); max-width: 460px; }
.files h2 {
  margin: 12px 14px 4px; font-size: 11px; font-weight: 500; letter-spacing: 0.04em;
  text-transform: uppercase; color: var(--zen-text-faint);
}
.file {
  display: flex; align-items: center; gap: 6px; width: 100%;
  padding: 4px 14px; border: none; background: none; text-align: left;
  font-family: var(--zen-font-sans); font-size: 13px; color: var(--zen-text-secondary); cursor: pointer;
}
.file:hover { background: rgba(27, 28, 30, 0.04); }
.file.muted { color: var(--zen-text-faint); }
.file.on, .file.on:hover { background: #F7C7CE; color: var(--zen-red); font-weight: 500; }
.file-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.dot { flex: none; width: 8px; height: 8px; margin-left: auto; border-radius: 50%; background: var(--zen-red); }
.code-pane { position: relative; min-width: 0; display: flex; flex-direction: column; border-right: 1px solid var(--zen-border); background: var(--zen-panel); }
.tabs {
  flex: none; display: flex; overflow-x: auto;
  border-bottom: 1px solid var(--zen-border); background: var(--zen-bg);
  font-family: var(--zen-font-sans);
}
.tabs::-webkit-scrollbar { height: 0; }
.tab {
  flex: none; display: flex; align-items: center; gap: 6px;
  height: 32px; padding: 0 6px 0 12px; box-sizing: border-box;
  border-right: 1px solid var(--zen-border);
  font-size: 13px; color: var(--zen-text-secondary); cursor: pointer; user-select: none;
}
.tab:hover { background: rgba(27, 28, 30, 0.04); }
.tab.on, .tab.on:hover { background: #F7C7CE; color: var(--zen-red); font-weight: 500; }
.tab:focus-visible { outline: 2px solid var(--zen-red); outline-offset: -2px; }
.tab-name { max-width: 180px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.tab .dot { margin-left: 0; }
.close {
  width: 20px; height: 20px; padding: 0; border: none; border-radius: 2px; background: none;
  font-size: 15px; line-height: 1; color: var(--zen-text-faint); cursor: pointer;
}
.close:hover { background: rgba(27, 28, 30, 0.08); color: var(--zen-ink); }
.code-area { position: relative; flex: 1; min-height: 0; }
.code { position: absolute; inset: 0; }
.code.hidden { visibility: hidden; }
.message {
  position: absolute; inset: 0; display: grid; place-items: center; padding: 24px; text-align: center;
  font-family: var(--zen-font-sans); font-size: 13px; color: var(--zen-text-muted);
}
.frame > .message { position: static; flex: 1; }
.preview-pane { position: relative; min-width: 0; background: white; }
iframe { width: 100%; height: 100%; border: none; display: block; background: white; }
.preview-error {
  position: absolute; left: 0; right: 0; bottom: 0;
  padding: 8px 12px; background: #FBEDEF; border-top: 1px solid #F0C5CC;
  font-family: var(--zen-font-sans); font-size: 12px; color: var(--zen-red-dark);
}
.backdrop {
  position: fixed; inset: 0; z-index: 10; display: flex; justify-content: center; align-items: flex-start;
  padding-top: 16vh; background: rgba(28, 27, 24, 0.18);
}
.confirm {
  padding: 18px 22px; background: var(--zen-panel);
  border: 1px solid var(--zen-border); border-radius: 2px; box-shadow: 0 14px 34px rgba(27, 28, 30, 0.2);
  font-family: var(--zen-font-sans);
}
.confirm p { margin: 0 0 14px; font-size: 14px; color: var(--zen-ink); }
.cover-dialog { width: 560px; }
.cover-dialog h2 { margin: 0 0 14px; font-size: 16px; font-weight: 500; color: var(--zen-ink); }
.cover-now { display: flex; gap: 18px; margin-bottom: 16px; }
.cover-now img, .no-cover { flex: none; width: 120px; height: 180px; object-fit: contain; background: #F0F0EC; border: 1px solid var(--zen-border); }
.no-cover { display: grid; place-items: center; font-size: 12px; color: var(--zen-text-faint); text-align: center; }
.cover-text p { margin: 0 0 8px; font-size: 13px; color: var(--zen-text-secondary); }
.cover-text .cover-note { margin-top: 12px; font-size: 12px; color: var(--zen-text-faint); }
.confirm .cover-error { margin: 0 0 12px; font-size: 12px; color: var(--zen-red); }
.choices { display: flex; gap: 8px; }
</style>
