#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod config;
mod pty;
mod shells;
mod vibrancy;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use config::AppConfig;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use pty::{PtyEvent, PtyManager};
use serde::Deserialize;
use serde_json::json;
use std::sync::{Arc, Mutex};
use tao::dpi::LogicalSize;
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Fullscreen, WindowBuilder};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIconBuilder};
use wry::WebViewBuilder;

#[derive(Debug)]
enum UserEvent {
    Ipc(String),
    Pty(PtyEvent),
    HotKeyPressed,
    TrayMenu(String),
}

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum IpcMessage {
    Init,
    SpawnTab {
        tab_id: u32,
        shell_id: String,
        cols: u16,
        rows: u16,
    },
    PtyInput {
        tab_id: u32,
        data: String,
    },
    PtyResize {
        tab_id: u32,
        cols: u16,
        rows: u16,
    },
    CloseTab {
        tab_id: u32,
    },
    SaveConfig {
        config: AppConfig,
    },
    WindowMinimize,
    WindowToggleMaximize,
    WindowClose,
    WindowDrag,
    WindowToggleFullscreen,
    ClipboardWrite {
        text: String,
    },
    ClipboardRead {
        req_id: u32,
    },
}

fn parse_hotkey(spec: &str) -> HotKey {
    let mut mods = Modifiers::empty();
    let mut code = Code::KeyT;

    for part in spec.split('+').map(|s| s.trim().to_ascii_uppercase()) {
        match part.as_str() {
            "ALT" => mods |= Modifiers::ALT,
            "CTRL" | "CONTROL" => mods |= Modifiers::CONTROL,
            "SHIFT" => mods |= Modifiers::SHIFT,
            "SUPER" | "WIN" | "META" => mods |= Modifiers::SUPER,
            "A" => code = Code::KeyA,
            "B" => code = Code::KeyB,
            "C" => code = Code::KeyC,
            "D" => code = Code::KeyD,
            "E" => code = Code::KeyE,
            "F" => code = Code::KeyF,
            "G" => code = Code::KeyG,
            "H" => code = Code::KeyH,
            "I" => code = Code::KeyI,
            "J" => code = Code::KeyJ,
            "K" => code = Code::KeyK,
            "L" => code = Code::KeyL,
            "M" => code = Code::KeyM,
            "N" => code = Code::KeyN,
            "O" => code = Code::KeyO,
            "P" => code = Code::KeyP,
            "Q" => code = Code::KeyQ,
            "R" => code = Code::KeyR,
            "S" => code = Code::KeyS,
            "T" => code = Code::KeyT,
            "U" => code = Code::KeyU,
            "V" => code = Code::KeyV,
            "W" => code = Code::KeyW,
            "X" => code = Code::KeyX,
            "Y" => code = Code::KeyY,
            "Z" => code = Code::KeyZ,
            "`" | "BACKQUOTE" | "TILDE" => code = Code::Backquote,
            "SPACE" => code = Code::Space,
            "F1" => code = Code::F1,
            "F2" => code = Code::F2,
            "F12" => code = Code::F12,
            _ => {}
        }
    }

    if mods.is_empty() {
        mods = Modifiers::ALT;
    }
    HotKey::new(Some(mods), code)
}

fn create_tray_icon() -> Option<Icon> {
    // 32x32 crisp dark rounded terminal badge with neon green ">_"
    let w = 32usize;
    let h = 32usize;
    let mut rgba = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 4;
            let dx = (x as f32 - 15.5).abs();
            let dy = (y as f32 - 15.5).abs();
            let in_box = dx <= 13.5 && dy <= 13.5 && (dx + dy <= 24.0);
            if in_box {
                // Dark background #1c1d24
                rgba[idx] = 28;
                rgba[idx + 1] = 29;
                rgba[idx + 2] = 36;
                rgba[idx + 3] = 255;

                // Subtle border
                if dx > 12.0 || dy > 12.0 {
                    rgba[idx] = 85;
                    rgba[idx + 1] = 90;
                    rgba[idx + 2] = 115;
                }

                // Draw ">" glyph in bright green
                let is_gt = (x >= 7 && x <= 14 && y >= 10 && y <= 22)
                    && (((y as isize - 16).abs() - (14 - x as isize)).abs() <= 1);
                // Draw "_" glyph in bright green
                let is_us = x >= 16 && x <= 24 && y >= 20 && y <= 22;

                if is_gt || is_us {
                    rgba[idx] = 74;
                    rgba[idx + 1] = 222;
                    rgba[idx + 2] = 128;
                    rgba[idx + 3] = 255;
                }
            }
        }
    }
    Icon::from_rgba(rgba, w as u32, h as u32).ok()
}

fn eval_dispatch(webview: &wry::WebView, event_name: &str, payload: serde_json::Value) {
    let payload_str = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string());
    let js = format!(
        "window.__velotermReceive && window.__velotermReceive({:?}, {});",
        event_name, payload_str
    );
    let _ = webview.evaluate_script(&js);
}

fn main() {
    let config = Arc::new(Mutex::new(AppConfig::load()));
    let pty_manager = Arc::new(Mutex::new(PtyManager::new()));

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("VeloTerm")
        .with_inner_size(LogicalSize::new(1020.0, 640.0))
        .with_min_inner_size(LogicalSize::new(560.0, 360.0))
        .with_decorations(false)
        .with_resizable(true)
        .build(&event_loop)
        .expect("Failed to create window");

    vibrancy::apply_window_style(&window);

    // Global Hotkey (default Alt+T)
    let hotkey_manager = GlobalHotKeyManager::new().ok();
    let mut active_hotkey: Option<HotKey> = None;
    if let Some(ref mgr) = hotkey_manager {
        let hk = parse_hotkey(&config.lock().unwrap().global_hotkey);
        if mgr.register(hk).is_ok() {
            active_hotkey = Some(hk);
        }
    }

    // Forward GlobalHotKeyEvent to event loop
    let hk_proxy = proxy.clone();
    GlobalHotKeyEvent::set_event_handler(Some(move |ev: GlobalHotKeyEvent| {
        if ev.state == HotKeyState::Pressed {
            let _ = hk_proxy.send_event(UserEvent::HotKeyPressed);
        }
    }));

    // System Tray
    let tray_menu = Menu::new();
    let item_toggle = MenuItem::with_id("toggle", "Show / Hide (Alt+T)", true, None);
    let item_new_pwsh = MenuItem::with_id("new_pwsh", "New PowerShell 7 Tab", true, None);
    let item_settings = MenuItem::with_id("settings", "Settings (Alt+.)", true, None);
    let item_quit = MenuItem::with_id("quit", "Quit VeloTerm", true, None);
    let _ = tray_menu.append_items(&[&item_toggle, &item_new_pwsh, &item_settings, &item_quit]);

    let _tray_icon = create_tray_icon().and_then(|icon| {
        TrayIconBuilder::new()
            .with_menu(Box::new(tray_menu))
            .with_tooltip("VeloTerm (Alt+T)")
            .with_icon(icon)
            .build()
            .ok()
    });

    let menu_proxy = proxy.clone();
    MenuEvent::set_event_handler(Some(move |ev: MenuEvent| {
        let _ = menu_proxy.send_event(UserEvent::TrayMenu(ev.id.0));
    }));

    let ipc_proxy = proxy.clone();
    let webview = WebViewBuilder::new()
        .with_custom_protocol("veloterm".into(), |_webview_id, req| {
            assets::handle_protocol(req)
        })
        .with_url("veloterm://localhost/index.html")
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.into_body()));
        })
        .build(&window)
        .expect("Failed to build WebView2");

    let mut is_hidden = false;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::NewEvents(StartCause::Init) => {}
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } => {
                eval_dispatch(&webview, "focus_terminal", json!({}));
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                let hide = config.lock().unwrap().hide_to_tray_on_close;
                if hide {
                    window.set_visible(false);
                    is_hidden = true;
                } else {
                    pty_manager.lock().unwrap().close_all();
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(UserEvent::HotKeyPressed) => {
                if is_hidden || window.is_minimized() || !window.is_focused() {
                    window.set_visible(true);
                    window.set_minimized(false);
                    vibrancy::force_foreground(&window);
                    is_hidden = false;
                    eval_dispatch(&webview, "focus_terminal", json!({}));
                } else {
                    window.set_visible(false);
                    is_hidden = true;
                }
            }
            Event::UserEvent(UserEvent::TrayMenu(id)) => match id.as_str() {
                "toggle" => {
                    if is_hidden || window.is_minimized() {
                        window.set_visible(true);
                        window.set_minimized(false);
                        vibrancy::force_foreground(&window);
                        is_hidden = false;
                        eval_dispatch(&webview, "focus_terminal", json!({}));
                    } else {
                        window.set_visible(false);
                        is_hidden = true;
                    }
                }
                "new_pwsh" => {
                    window.set_visible(true);
                    window.set_minimized(false);
                    vibrancy::force_foreground(&window);
                    is_hidden = false;
                    eval_dispatch(&webview, "new_tab", json!({ "shell_id": "pwsh" }));
                }
                "settings" => {
                    window.set_visible(true);
                    window.set_minimized(false);
                    vibrancy::force_foreground(&window);
                    is_hidden = false;
                    eval_dispatch(&webview, "open_settings", json!({}));
                }
                "quit" => {
                    pty_manager.lock().unwrap().close_all();
                    *control_flow = ControlFlow::Exit;
                }
                _ => {}
            },
            Event::UserEvent(UserEvent::Pty(pty_ev)) => match pty_ev {
                PtyEvent::Output { tab_id, data_b64 } => {
                    eval_dispatch(
                        &webview,
                        "pty_output",
                        json!({ "tab_id": tab_id, "data_b64": data_b64 }),
                    );
                }
                PtyEvent::Exit { tab_id } => {
                    eval_dispatch(&webview, "pty_exit", json!({ "tab_id": tab_id }));
                }
            },
            Event::UserEvent(UserEvent::Ipc(raw)) => {
                let Ok(msg) = serde_json::from_str::<IpcMessage>(&raw) else {
                    return;
                };
                match msg {
                    IpcMessage::Init => {
                        let cfg = config.lock().unwrap().clone();
                        let user_dir = cfg.resolved_startup_dir().to_string_lossy().to_string();
                        let detected = shells::detect_shells();
                        eval_dispatch(
                            &webview,
                            "init_data",
                            json!({
                                "config": cfg,
                                "shells": detected,
                                "user_dir": user_dir,
                                "config_path": AppConfig::config_path().to_string_lossy().to_string(),
                            }),
                        );
                    }
                    IpcMessage::SpawnTab {
                        tab_id,
                        shell_id,
                        cols,
                        rows,
                    } => {
                        let cfg = config.lock().unwrap().clone();
                        let p = proxy.clone();
                        let res = pty_manager.lock().unwrap().spawn(
                            tab_id,
                            &shell_id,
                            cols,
                            rows,
                            &cfg,
                            move |ev| {
                                let _ = p.send_event(UserEvent::Pty(ev));
                            },
                        );
                        match res {
                            Ok((resolved_shell, cwd)) => {
                                eval_dispatch(
                                    &webview,
                                    "tab_spawned",
                                    json!({
                                        "tab_id": tab_id,
                                        "shell_id": resolved_shell,
                                        "cwd": cwd,
                                    }),
                                );
                            }
                            Err(err) => {
                                let msg_b64 = BASE64
                                    .encode(format!("\r\n\x1b[31m[VeloTerm Error]\x1b[0m {}\r\n", err));
                                eval_dispatch(
                                    &webview,
                                    "pty_output",
                                    json!({ "tab_id": tab_id, "data_b64": msg_b64 }),
                                );
                            }
                        }
                    }
                    IpcMessage::PtyInput { tab_id, data } => {
                        pty_manager.lock().unwrap().write(tab_id, data.as_bytes());
                    }
                    IpcMessage::PtyResize { tab_id, cols, rows } => {
                        pty_manager.lock().unwrap().resize(tab_id, cols, rows);
                    }
                    IpcMessage::CloseTab { tab_id } => {
                        pty_manager.lock().unwrap().close(tab_id);
                    }
                    IpcMessage::SaveConfig { config: new_cfg } => {
                        let old_hotkey = config.lock().unwrap().global_hotkey.clone();
                        let _ = new_cfg.save();
                        if old_hotkey != new_cfg.global_hotkey {
                            if let Some(ref mgr) = hotkey_manager {
                                if let Some(prev) = active_hotkey.take() {
                                    let _ = mgr.unregister(prev);
                                }
                                let next = parse_hotkey(&new_cfg.global_hotkey);
                                if mgr.register(next).is_ok() {
                                    active_hotkey = Some(next);
                                }
                            }
                        }
                        *config.lock().unwrap() = new_cfg.clone();
                        eval_dispatch(&webview, "config_saved", json!({ "config": new_cfg }));
                    }
                    IpcMessage::WindowMinimize => {
                        window.set_minimized(true);
                    }
                    IpcMessage::WindowToggleMaximize => {
                        window.set_maximized(!window.is_maximized());
                    }
                    IpcMessage::WindowClose => {
                        let hide = config.lock().unwrap().hide_to_tray_on_close;
                        if hide {
                            window.set_visible(false);
                            is_hidden = true;
                        } else {
                            pty_manager.lock().unwrap().close_all();
                            *control_flow = ControlFlow::Exit;
                        }
                    }
                    IpcMessage::WindowDrag => {
                        let _ = window.drag_window();
                    }
                    IpcMessage::WindowToggleFullscreen => {
                        if window.fullscreen().is_some() {
                            window.set_fullscreen(None);
                        } else {
                            window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                        }
                    }
                    IpcMessage::ClipboardWrite { text } => {
                        if let Ok(mut cb) = arboard::Clipboard::new() {
                            let _ = cb.set_text(text);
                        }
                    }
                    IpcMessage::ClipboardRead { req_id } => {
                        let text = arboard::Clipboard::new()
                            .ok()
                            .and_then(|mut cb| cb.get_text().ok())
                            .unwrap_or_default();
                        eval_dispatch(
                            &webview,
                            "clipboard_data",
                            json!({ "req_id": req_id, "text": text }),
                        );
                    }
                }
            }
            _ => {}
        }
    });
}
