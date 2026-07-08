// Francis-OS desktop shell. Thin on purpose: every command is a wrapper
// around francis-core, so all logic stays in the tested crate and the HUD
// stays a lens. Reads both stores, holds nothing.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use chrono::Local;
use francis_core::rusqlite::Connection;
use francis_core::{actions, db, francis, queries, seed, vault::Vault};
use tauri::{Manager, State};

struct AppState {
    conn: Mutex<Connection>,
    vault: Vault,
    ollama: francis::OllamaClient,
    local_system_prompt: String,
}

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Everything the HUD renders, in one call.
#[tauri::command]
fn snapshot(state: State<AppState>) -> Result<serde_json::Value, String> {
    let conn = state.conn.lock().map_err(err)?;
    queries::hud_snapshot(&conn, Local::now().date_naive()).map_err(err)
}

/// Execute a Francis JSON action (from the local model, Claude, or a HUD quick-form).
#[tauri::command]
fn dispatch(state: State<AppState>, action_json: String) -> Result<serde_json::Value, String> {
    let conn = state.conn.lock().map_err(err)?;
    let out = actions::dispatch_json(
        &conn,
        &state.vault,
        Local::now().naive_local(),
        &action_json,
    )
    .map_err(err)?;
    Ok(serde_json::json!({ "summary": out.summary }))
}

/// Natural language in → route local/cloud. Local: Ollama emits a JSON
/// action and we dispatch it. Cloud intents return `route: "cloud"` so the
/// HUD hands off to the scheduled/deep Claude path instead of burning
/// credits inline.
#[tauri::command]
fn francis_say(
    state: State<AppState>,
    utterance: String,
    force_deep: Option<bool>,
) -> Result<serde_json::Value, String> {
    let deep = force_deep.unwrap_or(false) || francis::route(&utterance) == francis::Route::Cloud;
    if deep {
        let conn = state.conn.lock().map_err(err)?;
        let context =
            francis::brief_context(&conn, Local::now().date_naive()).map_err(err)?;
        return Ok(serde_json::json!({ "route": "cloud", "context": context }));
    }
    let action_json = state
        .ollama
        .action_for(&state.local_system_prompt, &utterance)
        .map_err(err)?;
    let conn = state.conn.lock().map_err(err)?;
    let out = actions::dispatch_json(
        &conn,
        &state.vault,
        Local::now().naive_local(),
        &action_json,
    )
    .map_err(err)?;
    Ok(serde_json::json!({ "route": "local", "summary": out.summary }))
}

/// Context blob for the Morning Briefing / Evening Wrap prompts.
#[tauri::command]
fn brief_context(state: State<AppState>) -> Result<serde_json::Value, String> {
    let conn = state.conn.lock().map_err(err)?;
    francis::brief_context(&conn, Local::now().date_naive()).map_err(err)
}

/// Read a vault note (for the HUD's log/idea viewers).
#[tauri::command]
fn read_note(state: State<AppState>, rel_path: String) -> Result<String, String> {
    state.vault.read_note(&rel_path).map_err(err)
}

fn data_dir(app: &tauri::App) -> PathBuf {
    app.path()
        .app_data_dir()
        .expect("no app data dir")
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = data_dir(app);
            fs::create_dir_all(&dir)?;
            let conn = db::open(dir.join("ledger.db"))?;
            seed::seed(&conn)?; // idempotent — v1.1 baseline on first boot
            let vault = Vault::open(dir.join("vault"))?;
            let local_system_prompt = include_str!("../../francis/prompts/local-system.md").to_string();
            app.manage(AppState {
                conn: Mutex::new(conn),
                vault,
                ollama: francis::OllamaClient::default(),
                local_system_prompt,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            snapshot,
            dispatch,
            francis_say,
            brief_context,
            read_note
        ])
        .run(tauri::generate_context!())
        .expect("error while running Francis-OS");
}
