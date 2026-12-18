use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};
use tokio::io::{AsyncWriteExt, BufWriter};
use user_idle::UserIdle;
use zip::ZipArchive;

const ASSETS_ZIP_URL: &str =
    "https://github.com/saintation/uniqlock/archive/0b6d31c3ac8baaeb800df17418cd0c37909a9698.zip";
const MAX_ZIP_ENTRIES: usize = 10_000;
const MAX_SINGLE_FILE_BYTES: u64 = 500 * 1024 * 1024; // 500 MB
const MAX_TOTAL_EXTRACTED_BYTES: u64 = 4 * 1024 * 1024 * 1024; // 4 GB

const VOLUME_OPTIONS: &[(u8, &str, &str)] = &[
    (100, "vol_100", "Volume: 100%"),
    (75, "vol_75", "Volume: 75%"),
    (50, "vol_50", "Volume: 50%"),
    (25, "vol_25", "Volume: 25%"),
    (0, "vol_0", "Mute"),
];

const SIZE_OPTIONS: &[(&str, &str, &str)] = &[
    ("small", "size_small", "Size: Small"),
    ("medium", "size_medium", "Size: Medium"),
    ("large", "size_large", "Size: Large"),
];

const IDLE_OPTIONS: &[(u64, &str, &str)] = &[
    (5, "idle_5", "5 Seconds"),
    (30, "idle_30", "30 Seconds"),
    (60, "idle_60", "1 Minute"),
    (300, "idle_300", "5 Minutes"),
];

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
#[serde(default)]
struct AppSettings {
    volume: u8,
    size: String,
    idle_secs: u64,
    always_on: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            volume: 100,
            size: "large".to_string(),
            idle_secs: 5,
            always_on: false,
        }
    }
}

impl AppSettings {
    fn sanitized(mut self) -> Self {
        if !VOLUME_OPTIONS.iter().any(|(v, _, _)| *v == self.volume) {
            self.volume = 100;
        }
        if !SIZE_OPTIONS.iter().any(|(s, _, _)| *s == self.size) {
            self.size = "large".to_string();
        }
        if !IDLE_OPTIONS
            .iter()
            .any(|(secs, _, _)| *secs == self.idle_secs)
        {
            self.idle_secs = 5;
        }
        self
    }
}

struct AppState {
    idle_threshold: AtomicU64,
    always_on: AtomicBool,
    manual_shown: AtomicBool,
    is_visible: AtomicBool,
    is_downloading: AtomicBool,
    download_item: MenuItem<Wry>,
    always_on_item: CheckMenuItem<Wry>,
    vol_items: Vec<(u8, CheckMenuItem<Wry>)>,
    size_items: Vec<(String, CheckMenuItem<Wry>)>,
    idle_items: Vec<(u64, CheckMenuItem<Wry>)>,
    settings: Mutex<AppSettings>,
}

#[derive(serde::Serialize)]
struct InitialState {
    volume: f32,
    is_visible: bool,
}

#[derive(serde::Serialize)]
struct MediaAssets {
    day_videos: Vec<String>,
    day_audio: Vec<String>,
    night_videos: Vec<String>,
    night_audio: Vec<String>,
    hour_videos: Vec<String>,
}

struct DownloadFlagGuard {
    app: AppHandle,
}

impl Drop for DownloadFlagGuard {
    fn drop(&mut self) {
        if let Some(state) = self.app.try_state::<AppState>() {
            state.is_downloading.store(false, Ordering::SeqCst);
        }
    }
}

struct TempFileGuard {
    path: PathBuf,
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn size_to_logical(size: &str) -> (f64, f64) {
    match size {
        "small" => (426.0, 240.0),
        "medium" => (640.0, 360.0),
        "large" => (854.0, 480.0),
        _ => (854.0, 480.0),
    }
}

fn settings_file_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|d| d.join("settings.json"))
}

fn load_settings(app: &AppHandle) -> AppSettings {
    if let Some(path) = settings_file_path(app) {
        if let Ok(content) = std::fs::read_to_string(path) {
            if let Ok(parsed) = serde_json::from_str::<AppSettings>(&content) {
                return parsed.sanitized();
            }
        }
    }
    AppSettings::default()
}

fn save_settings(app: &AppHandle, settings: &AppSettings) {
    if let Some(path) = settings_file_path(app) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(settings) {
            let _ = std::fs::write(path, json);
        }
    }
}

fn update_tray_status(app: &AppHandle, tooltip: &str, menu_text: &str, enabled: bool) {
    if let Some(tray) = app.tray_by_id("main_tray") {
        let _ = tray.set_tooltip(Some(tooltip));
    }
    if let Some(state) = app.try_state::<AppState>() {
        let _ = state.download_item.set_text(menu_text);
        let _ = state.download_item.set_enabled(enabled);
    }
}

fn position_window_bottom_right(window: &tauri::WebviewWindow, logical_size: Option<(f64, f64)>) {
    if let Ok(Some(monitor)) = window.current_monitor() {
        let monitor_pos = monitor.position();
        let monitor_size = monitor.size();
        let scale = monitor.scale_factor();

        let (win_w, win_h) = match logical_size {
            Some((w, h)) => ((w * scale).round() as u32, (h * scale).round() as u32),
            None => {
                let outer = window.outer_size().unwrap_or_default();
                (outer.width, outer.height)
            }
        };

        let margin_x = (20.0 * scale).round() as u32;
        let margin_y = (40.0 * scale).round() as u32;

        let offset_x = monitor_size
            .width
            .saturating_sub(win_w.saturating_add(margin_x)) as i32;
        let offset_y = monitor_size
            .height
            .saturating_sub(win_h.saturating_add(margin_y)) as i32;

        let x = monitor_pos.x.saturating_add(offset_x);
        let y = monitor_pos.y.saturating_add(offset_y);

        let _ = window.set_position(tauri::Position::Physical(tauri::PhysicalPosition { x, y }));
    }
}

fn set_widget_visible(app: &AppHandle, visible: bool) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };

    let prev = state.is_visible.swap(visible, Ordering::SeqCst);
    if prev == visible {
        return;
    }

    if let Some(window) = app.get_webview_window("main") {
        if visible {
            let logical = state.settings.lock().ok().map(|s| size_to_logical(&s.size));
            position_window_bottom_right(&window, logical);
            let _ = window.show();
        } else {
            let _ = window.hide();
        }
    }

    let _ = app.emit("idle-state-changed", visible);
}

#[tauri::command]
fn get_initial_settings(app: AppHandle) -> InitialState {
    if let Some(state) = app.try_state::<AppState>() {
        let volume = state
            .settings
            .lock()
            .map(|s| f32::from(s.volume) / 100.0)
            .unwrap_or(1.0);
        let is_visible = state.is_visible.load(Ordering::SeqCst);
        return InitialState { volume, is_visible };
    }
    InitialState {
        volume: 1.0,
        is_visible: false,
    }
}

#[tauri::command]
fn get_media_list(app: AppHandle) -> MediaAssets {
    let mut assets = MediaAssets {
        day_videos: Vec::new(),
        day_audio: Vec::new(),
        night_videos: Vec::new(),
        night_audio: Vec::new(),
        hour_videos: Vec::new(),
    };

    if let Ok(dir) = app.path().app_data_dir() {
        let base_dir = dir.join("external_assets");
        let canonical_base = match base_dir.canonicalize() {
            Ok(p) => p,
            Err(_) => return assets,
        };

        let mut dirs_to_visit = vec![canonical_base.clone()];
        while let Some(current_dir) = dirs_to_visit.pop() {
            if let Ok(entries) = std::fs::read_dir(current_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        if let Ok(canon) = path.canonicalize() {
                            if canon.starts_with(&canonical_base) {
                                dirs_to_visit.push(canon);
                            }
                        }
                    } else if let Some(ext) = path.extension() {
                        let ext_lower = ext.to_string_lossy().to_lowercase();
                        let filename = path
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_lowercase();

                        if let Ok(canon_file) = path.canonicalize() {
                            if !canon_file.starts_with(&canonical_base) {
                                continue;
                            }
                            let raw_path = canon_file.to_string_lossy();
                            let full_path = raw_path
                                .strip_prefix(r"\\?\")
                                .unwrap_or(&raw_path)
                                .to_string();
                            if ext_lower == "webm" || ext_lower == "mp4" {
                                if filename.contains("hour") {
                                    assets.hour_videos.push(full_path);
                                } else if filename.contains("- night -")
                                    || filename.contains("night")
                                {
                                    assets.night_videos.push(full_path);
                                } else {
                                    assets.day_videos.push(full_path);
                                }
                            } else if ext_lower == "ogg" || ext_lower == "mp3" {
                                if filename.contains("night") {
                                    assets.night_audio.push(full_path);
                                } else {
                                    assets.day_audio.push(full_path);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    assets
}

fn extract_assets_zip(zip_path: &Path, target_dir: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|e| e.to_string())?;

    if archive.len() > MAX_ZIP_ENTRIES {
        return Err("Archive contains too many entries".to_string());
    }

    std::fs::create_dir_all(target_dir).map_err(|e| e.to_string())?;

    let mut total_extracted: u64 = 0;

    for i in 0..archive.len() {
        let file = archive.by_index(i).map_err(|e| e.to_string())?;
        let outpath = match file.enclosed_name() {
            Some(path) => path.to_owned(),
            None => continue,
        };

        let components: Vec<_> = outpath.components().collect();
        // Archive format: uniqlock-<hash>/reference/assets/...
        if components.len() > 3
            && components[1].as_os_str() == "reference"
            && components[2].as_os_str() == "assets"
        {
            let mut new_path = target_dir.to_path_buf();
            let mut valid = true;
            for comp in components.into_iter().skip(3) {
                match comp {
                    Component::Normal(part) => new_path.push(part),
                    _ => {
                        valid = false;
                        break;
                    }
                }
            }
            if !valid {
                continue;
            }

            if file.name().ends_with('/') {
                std::fs::create_dir_all(&new_path).map_err(|e| e.to_string())?;
            } else {
                if let Some(parent) = new_path.parent() {
                    if !parent.exists() {
                        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                    }
                }
                let mut outfile = std::fs::File::create(&new_path).map_err(|e| e.to_string())?;
                let mut limited = file.take(MAX_SINGLE_FILE_BYTES + 1);
                let copied =
                    std::io::copy(&mut limited, &mut outfile).map_err(|e| e.to_string())?;
                if copied > MAX_SINGLE_FILE_BYTES {
                    return Err("Extracted file exceeds safety size limit".to_string());
                }
                total_extracted = total_extracted.saturating_add(copied);
                if total_extracted > MAX_TOTAL_EXTRACTED_BYTES {
                    return Err("Total extracted archive exceeds safety size limit".to_string());
                }
            }
        }
    }

    Ok(())
}

async fn download_and_extract_assets(app: AppHandle) -> Result<(), String> {
    {
        let state = app
            .try_state::<AppState>()
            .ok_or_else(|| "Application state unavailable".to_string())?;

        if state
            .is_downloading
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Ok(());
        }
    }
    let _download_guard = DownloadFlagGuard { app: app.clone() };

    update_tray_status(
        &app,
        "UniQlock - Downloading media (0MB)...",
        "Downloading media (0MB)...",
        false,
    );

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;

    let mut response = client
        .get(ASSETS_ZIP_URL)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;

    let total_label = match response.content_length() {
        Some(len) if len > 0 => format!("{}MB", len / (1024 * 1024)),
        _ => "1.3GB".to_string(),
    };

    let cache_dir = app
        .path()
        .app_cache_dir()
        .or_else(|_| app.path().app_data_dir())
        .map_err(|e| e.to_string())?;
    tokio::fs::create_dir_all(&cache_dir)
        .await
        .map_err(|e| e.to_string())?;

    let zip_path = cache_dir.join("uniqlock_assets_download.zip");
    let _temp_guard = TempFileGuard {
        path: zip_path.clone(),
    };

    {
        let file = tokio::fs::File::create(&zip_path)
            .await
            .map_err(|e| e.to_string())?;
        let mut writer = BufWriter::new(file);

        let mut downloaded_bytes: u64 = 0;
        let mut last_reported_mb: u64 = 0;

        while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
            writer.write_all(&chunk).await.map_err(|e| e.to_string())?;
            downloaded_bytes = downloaded_bytes.saturating_add(chunk.len() as u64);
            let mb = downloaded_bytes / (1024 * 1024);
            if mb > last_reported_mb {
                last_reported_mb = mb;
                let msg = format!("Downloading media ({}MB / {})...", mb, total_label);
                update_tray_status(&app, &format!("UniQlock - {}", msg), &msg, false);
            }
        }
        writer.flush().await.map_err(|e| e.to_string())?;
    }

    update_tray_status(
        &app,
        "UniQlock - Extracting media files...",
        "Extracting media files...",
        false,
    );

    let app_data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let target_dir = app_data_dir.join("external_assets");
    let zip_for_extract = zip_path.clone();

    tauri::async_runtime::spawn_blocking(move || extract_assets_zip(&zip_for_extract, &target_dir))
        .await
        .map_err(|e| e.to_string())??;

    update_tray_status(
        &app,
        "UniQlock - Download Complete!",
        "Download Media Assets",
        true,
    );
    let _ = app.emit("assets-updated", ());
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(state) = app.try_state::<AppState>() {
                state.manual_shown.store(true, Ordering::SeqCst);
            }
            set_widget_visible(app, true);
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.set_focus();
            }
        }))
        .invoke_handler(tauri::generate_handler![
            get_media_list,
            get_initial_settings
        ])
        .setup(|app| {
            let app_handle = app.handle().clone();
            let initial_settings = load_settings(&app_handle);

            // Apply initial persisted window size
            if let Some(window) = app.get_webview_window("main") {
                let (w, h) = size_to_logical(&initial_settings.size);
                let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize {
                    width: w,
                    height: h,
                }));
            }

            let mut vol_items = Vec::with_capacity(VOLUME_OPTIONS.len());
            for &(vol, id, label) in VOLUME_OPTIONS {
                let item = CheckMenuItem::with_id(
                    app,
                    id,
                    label,
                    true,
                    vol == initial_settings.volume,
                    None::<&str>,
                )?;
                vol_items.push((vol, item));
            }
            let vol_refs: Vec<&dyn tauri::menu::IsMenuItem<Wry>> = vol_items
                .iter()
                .map(|(_, i)| i as &dyn tauri::menu::IsMenuItem<Wry>)
                .collect();
            let vol_submenu = Submenu::with_items(app, "Volume", true, &vol_refs)?;

            let mut size_items = Vec::with_capacity(SIZE_OPTIONS.len());
            for &(size_key, id, label) in SIZE_OPTIONS {
                let item = CheckMenuItem::with_id(
                    app,
                    id,
                    label,
                    true,
                    size_key == initial_settings.size,
                    None::<&str>,
                )?;
                size_items.push((size_key.to_string(), item));
            }
            let size_refs: Vec<&dyn tauri::menu::IsMenuItem<Wry>> = size_items
                .iter()
                .map(|(_, i)| i as &dyn tauri::menu::IsMenuItem<Wry>)
                .collect();
            let size_submenu = Submenu::with_items(app, "Size", true, &size_refs)?;

            let mut idle_items = Vec::with_capacity(IDLE_OPTIONS.len());
            for &(secs, id, label) in IDLE_OPTIONS {
                let item = CheckMenuItem::with_id(
                    app,
                    id,
                    label,
                    true,
                    secs == initial_settings.idle_secs,
                    None::<&str>,
                )?;
                idle_items.push((secs, item));
            }
            let idle_refs: Vec<&dyn tauri::menu::IsMenuItem<Wry>> = idle_items
                .iter()
                .map(|(_, i)| i as &dyn tauri::menu::IsMenuItem<Wry>)
                .collect();
            let idle_submenu = Submenu::with_items(app, "Idle Time", true, &idle_refs)?;

            let download_i =
                MenuItem::with_id(app, "download", "Download Media Assets", true, None::<&str>)?;

            let always_on_i = CheckMenuItem::with_id(
                app,
                "always_on",
                "Always On",
                true,
                initial_settings.always_on,
                None::<&str>,
            )?;

            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

            let menu = Menu::with_items(
                app,
                &[
                    &vol_submenu,
                    &size_submenu,
                    &idle_submenu,
                    &always_on_i,
                    &download_i,
                    &quit_i,
                ],
            )?;

            app_handle.manage(AppState {
                idle_threshold: AtomicU64::new(initial_settings.idle_secs),
                always_on: AtomicBool::new(initial_settings.always_on),
                manual_shown: AtomicBool::new(false),
                is_visible: AtomicBool::new(false),
                is_downloading: AtomicBool::new(false),
                download_item: download_i,
                always_on_item: always_on_i,
                vol_items,
                size_items,
                idle_items,
                settings: Mutex::new(initial_settings),
            });

            let icon = app
                .default_window_icon()
                .ok_or("Missing default window icon")?
                .clone();

            // System Tray setup
            TrayIconBuilder::with_id("main_tray")
                .icon(icon)
                .tooltip("UniQlock")
                .menu(&menu)
                .on_menu_event(|app, event| {
                    let id = event.id.as_ref();
                    if id == "quit" {
                        app.exit(0);
                    } else if id == "download" {
                        let app_clone = app.clone();
                        tauri::async_runtime::spawn(async move {
                            if let Err(e) = download_and_extract_assets(app_clone.clone()).await {
                                update_tray_status(
                                    &app_clone,
                                    "UniQlock - Download Error",
                                    "Download Media Assets (Retry)",
                                    true,
                                );
                                eprintln!("Download failed: {}", e);
                            }
                        });
                    } else if let Some(vol_str) = id.strip_prefix("vol_") {
                        if let Ok(vol_pct) = vol_str.parse::<u8>() {
                            if let Some(state) = app.try_state::<AppState>() {
                                for (v, item) in &state.vol_items {
                                    let _ = item.set_checked(*v == vol_pct);
                                }
                                if let Ok(mut settings) = state.settings.lock() {
                                    settings.volume = vol_pct;
                                    save_settings(app, &settings);
                                }
                            }
                            let _ = app.emit("volume-change", f32::from(vol_pct) / 100.0);
                        }
                    } else if let Some(size_key) = id.strip_prefix("size_") {
                        let (w, h) = size_to_logical(size_key);
                        if let Some(state) = app.try_state::<AppState>() {
                            for (key, item) in &state.size_items {
                                let _ = item.set_checked(key == size_key);
                            }
                            if let Ok(mut settings) = state.settings.lock() {
                                settings.size = size_key.to_string();
                                save_settings(app, &settings);
                            }
                        }
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize {
                                width: w,
                                height: h,
                            }));
                            position_window_bottom_right(&window, Some((w, h)));
                        }
                    } else if let Some(secs_str) = id.strip_prefix("idle_") {
                        if let Ok(secs) = secs_str.parse::<u64>() {
                            if let Some(state) = app.try_state::<AppState>() {
                                state.idle_threshold.store(secs, Ordering::SeqCst);
                                for (s, item) in &state.idle_items {
                                    let _ = item.set_checked(*s == secs);
                                }
                                if let Ok(mut settings) = state.settings.lock() {
                                    settings.idle_secs = secs;
                                    save_settings(app, &settings);
                                }
                            }
                        }
                    } else if id == "always_on" {
                        if let Some(state) = app.try_state::<AppState>() {
                            let is_checked = state.always_on_item.is_checked().unwrap_or(false);
                            state.always_on.store(is_checked, Ordering::SeqCst);
                            if !is_checked {
                                state.manual_shown.store(false, Ordering::SeqCst);
                            }
                            if let Ok(mut settings) = state.settings.lock() {
                                settings.always_on = is_checked;
                                save_settings(app, &settings);
                            }
                            set_widget_visible(app, is_checked);
                        }
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(state) = app.try_state::<AppState>() {
                            let currently_visible = state.is_visible.load(Ordering::SeqCst);
                            if currently_visible {
                                state.manual_shown.store(false, Ordering::SeqCst);
                                if state.always_on.swap(false, Ordering::SeqCst) {
                                    let _ = state.always_on_item.set_checked(false);
                                    if let Ok(mut settings) = state.settings.lock() {
                                        settings.always_on = false;
                                        save_settings(app, &settings);
                                    }
                                }
                                set_widget_visible(app, false);
                            } else {
                                state.manual_shown.store(true, Ordering::SeqCst);
                                set_widget_visible(app, true);
                            }
                        }
                    }
                })
                .build(app)?;

            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_millis(500));

                let Some(state) = app_handle.try_state::<AppState>() else {
                    break;
                };

                let is_always_on = state.always_on.load(Ordering::SeqCst);
                let is_manual = state.manual_shown.load(Ordering::SeqCst);
                let threshold_secs = state.idle_threshold.load(Ordering::SeqCst);

                let should_be_visible = if is_always_on || is_manual {
                    true
                } else if let Ok(idle_time) = UserIdle::get_time() {
                    idle_time.as_seconds() >= threshold_secs
                } else {
                    false
                };

                if should_be_visible != state.is_visible.load(Ordering::SeqCst) {
                    set_widget_visible(&app_handle, should_be_visible);
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
