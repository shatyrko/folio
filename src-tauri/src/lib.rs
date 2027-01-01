//! The Folio window: a thin shell around `folio-core`. The page asks by name, the engine checks and writes everything.

#[cfg(target_os = "linux")]
mod blur;
mod google;
mod single;

use folio_core::settings::Settings;
use folio_core::store::Store;
use serde_json::Value;
use single::{Start, Wish};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

pub(crate) type Cmd<T> = Result<T, String>;

pub(crate) fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

pub struct AppState {
    /// Or why it could not be opened; the window then says so.
    store: Mutex<Result<Store, String>>,
    settings: Mutex<Settings>,
    /// One sync at a time (the engine does not guard against two).
    sync_lock: Mutex<()>,
    /// A file the app was opened with and has not looked into yet.
    file: Mutex<Option<String>>,
}

/// Everything about contacts and settings: see `folio_core::commands`.
#[tauri::command]
async fn call(state: State<'_, AppState>, name: String, args: Value) -> Cmd<Value> {
    let mut store = state.store.lock().map_err(err)?;
    let store = store.as_mut().map_err(|e| e.clone())?;
    let mut settings = state.settings.lock().map_err(err)?;
    folio_core::commands::run(store, &mut settings, &name, &args)
}

/// The file the app was opened with. It is given only once.
#[tauri::command]
async fn shell_file(state: State<'_, AppState>) -> Cmd<Option<String>> {
    Ok(state.file.lock().map_err(err)?.take())
}

/// Can this desktop blur what is behind the window?
#[tauri::command]
async fn shell_glass(app: AppHandle) -> Cmd<bool> {
    #[cfg(target_os = "linux")]
    {
        let (tx, rx) = std::sync::mpsc::channel();
        app.run_on_main_thread(move || {
            let _ = tx.send(blur::available());
        })
        .map_err(err)?;
        rx.recv().map_err(err)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = app;
        Ok(false)
    }
}

/// Switches the blur on for the look Glass and off for the look Simple.
#[tauri::command]
async fn shell_blur(window: WebviewWindow, on: bool) -> Cmd<()> {
    #[cfg(target_os = "linux")]
    {
        let w = window.clone();
        window
            .run_on_main_thread(move || {
                if let Ok(w) = w.gtk_window() {
                    blur::set(&w, on);
                }
            })
            .map_err(err)?;
    }
    #[cfg(not(target_os = "linux"))]
    let _ = (window, on);
    Ok(())
}

/// Another start of Folio: the window comes to the front, with the file it was asked to open.
fn come_back(app: &AppHandle, wish: Wish) {
    let Some(window) = app.get_webview_window("main") else { return };
    let _ = window.unminimize();
    #[cfg(target_os = "linux")]
    {
        let w = window.clone();
        let _ = window.run_on_main_thread(move || {
            use gtk::prelude::GtkWindowExt;
            if let Ok(w) = w.gtk_window() {
                if let Some(token) = &wish.token {
                    w.set_startup_id(token);
                }
                w.present();
            }
        });
    }
    #[cfg(not(target_os = "linux"))]
    let _ = window.set_focus();
    if wish.file.is_some() {
        if let Ok(mut f) = app.state::<AppState>().file.lock() {
            *f = wish.file;
        }
        let _ = app.emit("open-file", ());
    }
}

/// The id of the app: of its window, its launcher entry and its icon. They have to be the same, or switchers and docks show no icon.
pub const APP_ID: &str = "dev.alecsh.Folio";

pub fn run() {
    // GTK gives the name of the program to the desktop as the id of the window
    #[cfg(target_os = "linux")]
    gtk::glib::set_prgname(Some(APP_ID));
    folio_core::store::take_over_old_folders();
    let root = std::env::var("FOLIO_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| folio_core::store::default_root());
    let wish = Wish::of_this_start();
    let listener = match single::start(&root, &wish) {
        Start::Second => return,
        Start::First(l) => l,
    };
    let store = Store::open(&root).map_err(|e| format!("{}: {e}", root.display()));
    let state = AppState { store: Mutex::new(store), settings: Mutex::new(Settings::load()), sync_lock: Mutex::new(()), file: Mutex::new(wish.file) };
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![call, shell_file, shell_glass, shell_blur, google::google_status, google::google_login, google::google_sync, google::google_logout])
        .setup(|app| {
            #[cfg(target_os = "linux")]
            if let Some(w) = app.get_webview_window("main") {
                blur::follow(&w.gtk_window()?);
            }
            if let Some(l) = listener {
                let handle = app.handle().clone();
                single::listen(l, move |wish| come_back(&handle, wish));
            }
            // the page shows the window when it is ready; should that ever fail, it is shown anyway
            if let Some(w) = app.get_webview_window("main") {
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    if !w.is_visible().unwrap_or(true) {
                        let _ = w.show();
                    }
                });
            }
            google::start_auto_sync(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Folio");
}
