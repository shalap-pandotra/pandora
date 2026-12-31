// Small behaviours every Pandora window shares.

/**
 * Stops the browser's own right-click menu (Back, Refresh, Save as, Print) in a document, as it
 * makes no sense in an app. Text fields keep theirs, for cut, copy and paste, and so does the
 * code editor. Pandora's own menus, like the list view's column menu, open as before. In a
 * development build the browser's menu stays everywhere, for Inspect.
 * Gives back a function that undoes it.
 * @param {Document} doc
 */
export function blockMenus(doc) {
  if (import.meta.env.DEV) return () => { };
  const onMenu = (/** @type {MouseEvent} */ e) => {
    const target = /** @type {any} */ (e.target);
    const editable = target && typeof target.closest === 'function' && target.closest('input, textarea, [contenteditable=""], [contenteditable="true"]');
    if (!editable) e.preventDefault();
  };
  doc.addEventListener('contextmenu', onMenu);
  return () => doc.removeEventListener('contextmenu', onMenu);
}

/**
 * Shows the whole text of anything cut short with an ellipsis, or a text field too narrow for
 * its text, as a tooltip on hover. Elements with a tooltip of their own keep it.
 * Gives back a function that undoes it.
 * @param {Document} doc
 */
export function fullTextOnHover(doc) {
  const onOver = (/** @type {MouseEvent} */ e) => {
    /** @type {any} */
    let el = e.target;
    // The cut-off text can be on the element under the pointer or a few levels up from it.
    for (let i = 0; el && el.nodeType === 1 && i < 4; i++, el = el.parentElement) {
      const field = el.tagName === 'INPUT' && (el.type === 'text' || el.type === 'search' || !el.type);
      const ellipsis = !field && getComputedStyle(el).textOverflow === 'ellipsis';
      if (!field && !ellipsis) continue;
      // A tooltip set here before is refreshed; one the app set is never touched.
      if (el.title && !el.dataset.fullText) return;
      const cut = el.scrollWidth > el.clientWidth + 1;
      const text = (field ? el.value : el.textContent ?? '').trim();
      if (cut && text) {
        el.title = text;
        el.dataset.fullText = '1';
      } else if (el.dataset.fullText) {
        el.removeAttribute('title');
        delete el.dataset.fullText;
      }
      return;
    }
  };
  doc.addEventListener('mouseover', onOver, true);
  return () => doc.removeEventListener('mouseover', onOver, true);
}
