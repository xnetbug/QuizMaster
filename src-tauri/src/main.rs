#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod archive;
use std::{fs, path::Path, sync::Mutex};
use serde_json::{json, Value};
use tauri::{Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};
struct AppState(Mutex<Value>);
#[tauri::command]
fn get_state(state: State<AppState>) -> Value { state.0.lock().unwrap().clone() }
#[tauri::command]
fn set_state(app: tauri::AppHandle, state: State<AppState>, value: Value) -> Result<(), String> {
 *state.0.lock().map_err(|e| e.to_string())? = value.clone();
 app.emit("state-changed", value).map_err(|e| e.to_string())
}
#[tauri::command]
fn finish_pre_media(app: tauri::AppHandle, state: State<AppState>, session: String) -> Result<(), String> {
 let mut current = state.0.lock().map_err(|e| e.to_string())?;
 if current.get("mode").and_then(Value::as_str) != Some("pre_media") || current.get("mediaSession").and_then(Value::as_str) != Some(session.as_str()) { return Ok(()); }
 current["mode"] = json!("question");
 current["mediaSession"] = Value::Null;
 current["audio"]["action"] = json!("pause");
 let value = current.clone();
 drop(current);
 app.emit("state-changed", value).map_err(|e| e.to_string())
}
#[tauri::command]
async fn save_quiz(path: String, quiz: Value) -> Result<(), String> {
 tauri::async_runtime::spawn_blocking(move || archive::save(Path::new(&path), &quiz)).await.map_err(|e| e.to_string())?
}
#[tauri::command]
async fn load_quiz(app: tauri::AppHandle, path: String) -> Result<Value, String> {
 let cache = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("quiz-assets");
 tauri::async_runtime::spawn_blocking(move || {
  let path = Path::new(&path);
  if path.extension().and_then(|s| s.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("zip")) { archive::load(path, &cache) }
  else { let data = fs::read_to_string(path).map_err(|e| e.to_string())?; serde_json::from_str(&data).map_err(|e| e.to_string()) }
 }).await.map_err(|e| e.to_string())?
}
#[tauri::command]
async fn display_window(app: tauri::AppHandle, action: String) -> Result<(), String> {
 match action.as_str() {
  "open" => { if let Some(w) = app.get_webview_window("display") { w.show().map_err(|e| e.to_string())?; w.set_focus().map_err(|e| e.to_string())?; } else { WebviewWindowBuilder::new(&app, "display", WebviewUrl::App("index.html".into())).title("Quizmaster Display").decorations(false).inner_size(1280.0,720.0).build().map_err(|e| e.to_string())?; } },
  "close" => { if let Some(w) = app.get_webview_window("display") { w.close().map_err(|e| e.to_string())?; } },
  "fullscreen" => { if let Some(w) = app.get_webview_window("display") { let full = w.is_fullscreen().map_err(|e| e.to_string())?; w.set_fullscreen(!full).map_err(|e| e.to_string())?; } else { return Err("Open the display first".into()); } },
  _ => return Err("Unknown display action".into())
 }; Ok(())
}
fn main() { tauri::Builder::default().plugin(tauri_plugin_dialog::init()).manage(AppState(Mutex::new(json!(null)))).invoke_handler(tauri::generate_handler![get_state,set_state,finish_pre_media,save_quiz,load_quiz,display_window]).run(tauri::generate_context!()).expect("error running Quizmaster"); }


