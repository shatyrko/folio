// The way to the engine. In the app that is Tauri, in a browser the test server (crates/folio-core/examples/serve.rs).
export const inApp = '__TAURI_INTERNALS__' in window;

let invoke;
export async function call(name, args = {}) {
  if (!inApp) {
    const r = await fetch('/api', { method: 'POST', body: JSON.stringify({ name, args }) }).then((r) => r.json());
    if ('error' in r) throw new Error(r.error);
    return r.ok;
  }
  invoke ??= (await import('@tauri-apps/api/core')).invoke;
  try {
    return name.startsWith('google_') || name.startsWith('shell_') ? await invoke(name, args) : await invoke('call', { name, args });
  } catch (e) {
    throw new Error(String(e?.message ?? e));
  }
}

// Choosing files: a real window of the desktop. In a browser a test can give the answer in `window.pickFile`.
const VCARD = { name: 'Contacts', extensions: ['vcf', 'vcard', 'csv'] };
export async function openFile(filters = [VCARD]) {
  if (!inApp) return window.pickFile?.() ?? null;
  return (await import('@tauri-apps/plugin-dialog')).open({ multiple: false, filters });
}
export async function saveFile(defaultPath, name, ext) {
  if (!inApp) return window.pickFile?.() ?? null;
  return (await import('@tauri-apps/plugin-dialog')).save({ defaultPath, filters: [{ name, extensions: [ext] }] });
}
export async function openUrl(url) {
  if (!inApp) return window.open(url, '_blank', 'noopener');
  return (await import('@tauri-apps/plugin-opener')).openUrl(url);
}

// The window. In a browser there is none, so nothing happens.
let cur;
const win = async () => (cur ??= (await import('@tauri-apps/api/window')).getCurrentWindow());
const ask = (f, other) => async (...a) => (inApp ? (await win())[f](...a) : other);
export const shell = {
  show: ask('show'), minimize: ask('minimize'), destroy: ask('destroy'), toggleMaximize: ask('toggleMaximize'), startDragging: ask('startDragging'), startResize: ask('startResizeDragging'),
  isFullscreen: async () => (inApp ? (await win()).isFullscreen() : !!document.fullscreenElement),
  setFullscreen: async (on) => (inApp ? (await win()).setFullscreen(on) : on ? document.documentElement.requestFullscreen() : document.exitFullscreen()),
  onClose: async (f) => inApp && (await win()).onCloseRequested(f),
  onResized: async (f) => (inApp ? (await win()).onResized(f) : window.addEventListener('resize', f)),
  listen: async (name, f) => inApp && (await import('@tauri-apps/api/event')).listen(name, (e) => f(e.payload)),
  async zoom(percent) {
    if (inApp) {
      await (await import('@tauri-apps/api/webview')).getCurrentWebview().setZoom(percent / 100);
      // three panes have to fit next to each other, but the window never has to be larger than the screen
      const { LogicalSize } = await import('@tauri-apps/api/dpi');
      await (await win()).setMinSize(new LogicalSize(Math.min((860 * percent) / 100, screen.availWidth * 0.8), Math.min((560 * percent) / 100, screen.availHeight * 0.8)));
    }
    else document.documentElement.style.zoom = percent / 100;
  },
};

export async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    // without permission for the clipboard the old way still works
    const t = Object.assign(document.createElement('textarea'), { value: text });
    document.body.append(t);
    t.select();
    document.execCommand('copy');
    t.remove();
  }
}
