use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::Manager;
use tauri_plugin_notification::NotificationExt;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Settings {
    pomodoro_duration: u32,
    short_break_duration: u32,
    long_break_duration: u32,
    sessions_until_long_break: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            pomodoro_duration: 25,
            short_break_duration: 5,
            long_break_duration: 15,
            sessions_until_long_break: 4,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Stats {
    completed_pomodoros: u32,
    completed_short_breaks: u32,
    completed_long_breaks: u32,
    total_minutes: u32,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            completed_pomodoros: 0,
            completed_short_breaks: 0,
            completed_long_breaks: 0,
            total_minutes: 0,
        }
    }
}

fn get_app_dir(app: tauri::AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .expect("Failed to get app data directory")
}

#[tauri::command]
fn save_settings(app: tauri::AppHandle, settings: Settings) -> Result<(), String> {
    let app_dir = get_app_dir(app);
    fs::create_dir_all(&app_dir).map_err(|e| e.to_string())?;

    let settings_path = app_dir.join("settings.json");
    let json = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    fs::write(settings_path, json).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
fn load_settings(app: tauri::AppHandle) -> Result<Settings, String> {
    let app_dir = get_app_dir(app);
    let settings_path = app_dir.join("settings.json");

    if settings_path.exists() {
        let json = fs::read_to_string(settings_path).map_err(|e| e.to_string())?;
        let settings: Settings = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        Ok(settings)
    } else {
        Ok(Settings::default())
    }
}

#[tauri::command]
fn save_stats(app: tauri::AppHandle, stats: Stats) -> Result<(), String> {
    let app_dir = get_app_dir(app);
    fs::create_dir_all(&app_dir).map_err(|e| e.to_string())?;

    let stats_path = app_dir.join("stats.json");
    let json = serde_json::to_string_pretty(&stats).map_err(|e| e.to_string())?;
    fs::write(stats_path, json).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
fn load_stats(app: tauri::AppHandle) -> Result<Stats, String> {
    let app_dir = get_app_dir(app);
    let stats_path = app_dir.join("stats.json");

    if stats_path.exists() {
        let json = fs::read_to_string(stats_path).map_err(|e| e.to_string())?;
        let stats: Stats = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        Ok(stats)
    } else {
        Ok(Stats::default())
    }
}

#[tauri::command]
async fn send_notification(
    app: tauri::AppHandle,
    title: String,
    body: String,
) -> Result<(), String> {
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
fn play_sound() -> Result<(), String> {
    // Aquí puedes implementar sonido usando rodio u otra librería
    // Por ahora solo simulamos
    println!("🔔 Playing notification sound");
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            save_settings,
            load_settings,
            save_stats,
            load_stats,
            send_notification,
            play_sound
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
