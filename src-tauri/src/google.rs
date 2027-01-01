//! Google Contacts: signing in, and the sync by hand and by the clock.

use crate::{err, AppState, Cmd};
use folio_core::google::api::{ApiError, HttpPeopleApi};
use folio_core::google::oauth::{self, TokenStore};
use folio_core::google::sync::{self, SyncOptions, SyncReport, SyncState};
use folio_core::settings::Settings;
use serde::Serialize;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;

#[derive(Serialize)]
pub struct GoogleStatus {
    configured: bool,
    signed_in: bool,
    account: String,
    two_way: bool,
    allow_deletes: bool,
    last_sync: u64,
}

fn status_of(settings: &Settings) -> GoogleStatus {
    let g = &settings.google;
    GoogleStatus {
        configured: !g.client_id.is_empty() && !g.client_secret.is_empty(),
        signed_in: matches!(TokenStore::new().load(), Ok(Some(_))),
        account: g.account.clone(),
        two_way: g.two_way,
        allow_deletes: g.allow_deletes,
        last_sync: g.last_sync,
    }
}

/// The links to the contacts of an account. They must not be used for another one.
fn forget_links(state: &AppState) -> Cmd<()> {
    if let Ok(store) = state.store.lock().map_err(err)?.as_ref() {
        let _ = std::fs::remove_file(SyncState::path(store.root()));
    }
    Ok(())
}

#[tauri::command]
pub async fn google_status(state: State<'_, AppState>) -> Cmd<GoogleStatus> {
    // a copy: a locked keyring may ask for a password first, and the window must not wait for that
    let settings = state.settings.lock().map_err(err)?.clone();
    Ok(status_of(&settings))
}

/// Opens the browser for the Google consent page and waits (up to 5 minutes) for the answer.
#[tauri::command]
pub async fn google_login(app: AppHandle, state: State<'_, AppState>) -> Cmd<GoogleStatus> {
    let (id, secret) = {
        let s = state.settings.lock().map_err(err)?;
        (s.google.client_id.trim().to_string(), s.google.client_secret.trim().to_string())
    };
    if id.is_empty() || secret.is_empty() {
        return Err("Enter the client ID and the client secret first.".into());
    }
    let handle = oauth::start(&id, &secret).map_err(err)?;
    app.opener().open_url(handle.auth_url.clone(), None::<&str>).map_err(err)?;
    let tokens = tauri::async_runtime::spawn_blocking(move || handle.wait(Duration::from_secs(300))).await.map_err(err)?.map_err(err)?;
    let mut s = state.settings.lock().map_err(err)?;
    if !s.google.account.is_empty() && s.google.account != tokens.email {
        forget_links(&state)?;
    }
    s.google.account = tokens.email.clone();
    s.save().map_err(err)?;
    Ok(status_of(&s))
}

fn run_sync(app: &AppHandle, dry_run: bool, auto: bool) -> Cmd<SyncReport> {
    let state = app.state::<AppState>();
    let _one_at_a_time = state.sync_lock.lock().map_err(err)?;
    let g = state.settings.lock().map_err(err)?.google.clone();
    if !matches!(TokenStore::new().load(), Ok(Some(_))) {
        return Err("Not connected to Google. Connect your account in the settings first.".into());
    }
    let api = {
        let g = g.clone();
        HttpPeopleApi::new(move || oauth::access_token(&g).map_err(ApiError::from))
    };
    // the automatic sync writes to Google only after you have run a two-way sync by hand once
    let two_way = g.two_way && (!auto || g.two_way_confirmed);
    let report = {
        let mut store = state.store.lock().map_err(err)?;
        let store = store.as_mut().map_err(|e| e.clone())?;
        let mut links = SyncState::load(store.root()).map_err(err)?;
        sync::sync(store, &api, &mut links, &SyncOptions { two_way, allow_remote_deletes: two_way && g.allow_deletes, dry_run }).map_err(err)?
    };
    if !dry_run {
        let mut s = state.settings.lock().map_err(err)?;
        s.google.last_sync = folio_core::now();
        s.google.two_way_confirmed |= two_way && !auto;
        let _ = s.save();
    }
    Ok(report)
}

#[tauri::command]
pub async fn google_sync(app: AppHandle, dry_run: bool) -> Cmd<SyncReport> {
    let handle = app.clone();
    let report = tauri::async_runtime::spawn_blocking(move || run_sync(&handle, dry_run, false)).await.map_err(err)??;
    if !dry_run {
        let _ = app.emit("contacts-changed", ());
    }
    Ok(report)
}

/// Revokes the token at Google and deletes it here; the contacts stay where they are.
#[tauri::command]
pub async fn google_logout(state: State<'_, AppState>) -> Cmd<()> {
    let g = state.settings.lock().map_err(err)?.google.clone();
    let _ = tauri::async_runtime::spawn_blocking(move || oauth::sign_out(&g)).await;
    {
        let mut s = state.settings.lock().map_err(err)?;
        s.google.account.clear();
        s.google.last_sync = 0;
        s.save().map_err(err)?;
    }
    forget_links(&state)
}

/// A sync every `auto_sync_minutes` (0 = off), while the app runs.
pub fn start_auto_sync(app: AppHandle) {
    std::thread::spawn(move || {
        let mut last = Instant::now();
        loop {
            std::thread::sleep(Duration::from_secs(30));
            let minutes = app.state::<AppState>().settings.lock().map(|s| s.google.auto_sync_minutes).unwrap_or(0);
            if minutes == 0 || last.elapsed() < Duration::from_secs(minutes as u64 * 60) {
                continue;
            }
            last = Instant::now();
            if run_sync(&app, false, true).is_ok() {
                let _ = app.emit("contacts-changed", ());
            }
        }
    });
}
