import init, { run } from './wasm/armory_schema_tracker.js';

// Keep in sync with STATE_STORAGE_KEY in src/model/state.rs.
const STATE_STORAGE_KEY = 'armory-schema-tracker-state';

function savedLanguage() {
  try {
    return JSON.parse(localStorage.getItem(STATE_STORAGE_KEY) || '{}').language;
  } catch {
    return undefined;
  }
}

let offlineRefreshScheduled = false;

function registerOfflineCache() {
  if (!('serviceWorker' in navigator)) return;
  if (navigator.serviceWorker.controller) {
    navigator.serviceWorker.addEventListener(
      'controllerchange',
      () => {
        if (offlineRefreshScheduled) return;
        offlineRefreshScheduled = true;
        window.location.reload();
      },
      { once: true },
    );
  }
  navigator.serviceWorker
    .register('./sw.js', { updateViaCache: 'none' })
    .catch((error) => console.warn('Offline cache registration failed:', error));
}

async function main() {
  const loading = document.getElementById('loading');
  const ru = savedLanguage() === 'ru';
  try {
    await init();
    await run();
    loading?.remove();
    registerOfflineCache();
  } catch (error) {
    console.error(ru ? 'Не удалось инициализировать Арсенал:' : 'Failed to initialize The Armory:', error);
    if (loading) loading.textContent = `${ru ? 'ОШИБКА ЗАГРУЗКИ' : 'FAILED TO LOAD'}: ${error?.message || error}`;
  }
}
main();
