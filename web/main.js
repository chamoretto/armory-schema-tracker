import init, { run } from './wasm/marathon_schema_tracker.js';

// gpui_web reads keyboard/IME input through a 1x1 transparent <input> it
// appends to the body. On touch-only devices keep the OS keyboard closed.
const touchOnly = window.matchMedia?.('(hover: none) and (pointer: coarse)').matches ?? false;
function keepKeyboardClosed(node) {
  if (node.tagName !== 'INPUT') return;
  if (touchOnly) {
    node.readOnly = true;
    node.setAttribute('inputmode', 'none');
  }
}
new MutationObserver((records) => {
  for (const record of records) record.addedNodes.forEach(keepKeyboardClosed);
}).observe(document.body, { childList: true });

async function main() {
  const loading = document.getElementById('loading');
  try {
    await init();
    await run();
    loading?.remove();
  } catch (error) {
    console.error('Failed to initialize The Armory:', error);
    if (loading) loading.textContent = `FAILED TO LOAD: ${error?.message || error}`;
  }
}
main();
