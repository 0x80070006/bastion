// SPDX-License-Identifier: GPL-3.0-or-later
//! Bastion desktop backend.
//!
//! All cryptography, key storage and relay communication live here; the webview only
//! receives already-verified data through typed commands (ADR-0005).

pub mod background;
pub mod commands;
pub mod core;
pub mod engine;
pub mod error;
pub mod model;
pub mod relay_client;
pub mod tiles;
pub mod vault;

use std::sync::Arc;
use std::time::Duration;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter as _, Manager, UserAttentionType, WindowEvent};

use crate::core::{AppCore, Paths, UiEvent};

/// Product name, injected at build time from `branding/product.json`.
pub const PRODUCT_NAME: &str = env!("BASTION_PRODUCT_NAME");

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Menu entry showing the background status (disabled, text only).
struct TrayStatus(MenuItem<tauri::Wry>);

/// Refreshes the notification-area tooltip and status line from the core state.
fn refresh_tray(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let Some(core) = app
            .try_state::<Arc<AppCore>>()
            .map(|c| Arc::clone(c.inner()))
        else {
            return;
        };
        let unlocked = core.is_unlocked().await;
        let online = core.connection() == crate::core::Connection::Online;
        let line = background::status_line(core.embedded_port(), unlocked, online);
        if let Some(status) = app.try_state::<TrayStatus>() {
            let _ = status.0.set_text(&line);
        }
        if let Some(tray) = app.tray_by_id("main") {
            let _ = tray.set_tooltip(Some(format!("{PRODUCT_NAME} : {line}")));
        }
    });
}

fn emitter(app: AppHandle) -> crate::core::Emitter {
    Arc::new(move |event| {
        if matches!(event, UiEvent::Changed | UiEvent::Locked) {
            refresh_tray(&app);
        }
        let name = match event {
            UiEvent::Changed => "bastion://changed",
            UiEvent::Attention => "bastion://attention",
            UiEvent::Locked => "bastion://locked",
        };
        let _ = app.emit(name, ());
        if event == UiEvent::Attention
            && let Some(window) = app.get_webview_window("main")
        {
            // In background mode the window is hidden: bring it back so a pairing request or a
            // phone alert is never missed.
            if !window.is_visible().unwrap_or(true) {
                let _ = window.show();
            }
            let _ = window.request_user_attention(Some(UserAttentionType::Critical));
        }
    })
}

/// Pushes a live stream frame to the webview as a base64 JPEG (payload stays off disk).
fn frame_sink(app: AppHandle) -> crate::core::FrameSink {
    use base64::Engine;
    Arc::new(move |device_id: &[u8], sequence: u64, jpeg: &[u8]| {
        let payload = serde_json::json!({
            "deviceId": hex::encode(device_id),
            "sequence": sequence,
            "jpeg": base64::engine::general_purpose::STANDARD.encode(jpeg),
        });
        let _ = app.emit("bastion://frame", payload);
    })
}

/// Pushes a live audio chunk to the webview as base64 PCM.
fn audio_sink(app: AppHandle) -> crate::core::AudioSink {
    use base64::Engine;
    Arc::new(
        move |device_id: &[u8], sequence: u64, pcm: &[u8], sample_rate: u32| {
            let payload = serde_json::json!({
                "deviceId": hex::encode(device_id),
                "sequence": sequence,
                "pcm": base64::engine::general_purpose::STANDARD.encode(pcm),
                "sampleRate": sample_rate,
            });
            let _ = app.emit("bastion://audio", payload);
        },
    )
}

/// Pushes a live screen-mirror frame to the webview as a base64 JPEG (payload stays off disk).
fn screen_sink(app: AppHandle) -> crate::core::ScreenSink {
    use base64::Engine;
    Arc::new(
        move |device_id: &[u8],
              sequence: u64,
              jpeg: &[u8],
              width: u32,
              height: u32,
              locked: bool| {
            let payload = serde_json::json!({
                "deviceId": hex::encode(device_id),
                "sequence": sequence,
                "jpeg": base64::engine::general_purpose::STANDARD.encode(jpeg),
                "width": width,
                "height": height,
                "locked": locked,
            });
            let _ = app.emit("bastion://screen", payload);
        },
    )
}

/// Pushes contact pages and call state to the webview (in memory only, never stored).
fn phone_sink(app: AppHandle) -> crate::core::PhoneSink {
    Arc::new(
        move |name: &str, device_id: &[u8], mut payload: serde_json::Value| {
            payload["deviceId"] = serde_json::Value::String(hex::encode(device_id));
            let _ = app.emit(&format!("bastion://{name}"), payload);
        },
    )
}

fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let status = MenuItem::with_id(app, "status", PRODUCT_NAME, false, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let open = MenuItem::with_id(app, "open", "Ouvrir / Open", true, None::<&str>)?;
    let lock = MenuItem::with_id(app, "lock", "Verrouiller / Lock", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quitter / Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&status, &separator, &open, &lock, &quit])?;
    app.manage(TrayStatus(status));
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip(PRODUCT_NAME)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main(app),
            "lock" => {
                let core = Arc::clone(app.state::<Arc<AppCore>>().inner());
                tauri::async_runtime::spawn(async move { core.lock().await });
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// Starts the Tauri application.
///
/// # Panics
/// Panics if the Tauri runtime cannot start (no window system available).
#[allow(clippy::expect_used, clippy::too_many_lines)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "warn".into()),
        )
        .init();
    let tile_http = tiles::http_client().ok();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app);
        }))
        .setup(|app| {
            let data = app.path().app_data_dir()?;
            let cache = app.path().app_cache_dir()?;
            std::fs::create_dir_all(&data)?;
            let core = AppCore::new(
                Paths::new(&data, &cache),
                emitter(app.handle().clone()),
                frame_sink(app.handle().clone()),
                audio_sink(app.handle().clone()),
                screen_sink(app.handle().clone()),
                phone_sink(app.handle().clone()),
            );
            app.manage(Arc::clone(&core));
            tauri::async_runtime::spawn(async move {
                let mut tick = tokio::time::interval(Duration::from_secs(20));
                loop {
                    tick.tick().await;
                    core.check_auto_lock().await;
                }
            });
            build_tray(app)?;
            refresh_tray(app.handle());
            // Started by the login entry: stay in the notification area, the relay keeps
            // listening for the phones. Otherwise open the window as usual.
            if !background::launched_in_background() {
                show_main(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the window keeps the app (relay, alerts) running in the tray.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .register_asynchronous_uri_scheme_protocol("tiles", move |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            let http = tile_http.clone();
            let path = request.uri().path().to_owned();
            tauri::async_runtime::spawn(async move {
                let core = Arc::clone(app.state::<Arc<AppCore>>().inner());
                let online = core
                    .read(|s| s.data.settings.online_map)
                    .await
                    .unwrap_or(false);
                let response = match &http {
                    Some(http) => tiles::serve(core.tiles_dir(), http, &path, online).await,
                    None => {
                        tiles::serve(core.tiles_dir(), &reqwest::Client::new(), &path, false).await
                    }
                };
                responder.respond(response);
            });
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_status,
            commands::suggested_host,
            commands::setup,
            commands::unlock,
            commands::lock,
            commands::touch,
            commands::devices,
            commands::device,
            commands::journal,
            commands::start_pairing,
            commands::cancel_pairing,
            commands::confirm_pairing,
            commands::send_command,
            commands::photos,
            commands::photo,
            commands::geofences,
            commands::set_geofences,
            commands::remote_input,
            commands::audio_play,
            commands::arm_wipe,
            commands::disarm_wipe,
            commands::send_sensitive,
            commands::forget_device,
            commands::settings,
            commands::update_settings,
            commands::set_launch_at_login,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start the Tauri runtime");
}
