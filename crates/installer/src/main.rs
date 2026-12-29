#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod install;
mod scanner;

use serde::Deserialize;
use serde_json::json;
use std::thread;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::WindowExtWindows;
use tao::window::WindowBuilder;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_ROUND,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, IDYES, MB_ICONINFORMATION, MB_YESNO,
};
use wry::WebViewBuilder;

const INSTALLER_HTML: &str = include_str!("../assets/installer.html");

#[derive(Debug)]
enum InstallerEvent {
    Ipc(String),
    Dispatch(String, serde_json::Value),
}

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum IpcCmd {
    Scan,
    BrowseFolder {
        initial: String,
    },
    InstallDeps {
        winget_ids: Vec<String>,
    },
    InstallApp {
        install_dir: String,
        create_desktop: bool,
        create_start_menu: bool,
        auto_start: bool,
        add_path: bool,
    },
    Launch {
        exe_path: String,
    },
    Drag,
    Close,
}

fn ensure_webview2_before_gui() {
    if scanner::check_webview2().is_some() {
        return;
    }
    let title: Vec<u16> = "VeloTerm Setup - Missing WebView2\0".encode_utf16().collect();
    let msg: Vec<u16> = "He thong chua co Microsoft Edge WebView2 Runtime.\nBan co muon tu dong cai dat ngay bay gio qua winget khong?\n\n(Microsoft Edge WebView2 Runtime is missing. Install automatically now?)\0"
        .encode_utf16()
        .collect();
    let res = unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            msg.as_ptr(),
            title.as_ptr(),
            MB_YESNO | MB_ICONINFORMATION,
        )
    };
    if res == IDYES {
        let _ = install::install_winget_package("Microsoft.EdgeWebView2Runtime", |_| {});
    }
}

fn main() {
    ensure_webview2_before_gui();

    let event_loop = EventLoopBuilder::<InstallerEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("VeloTerm Setup")
        .with_inner_size(LogicalSize::new(560.0, 460.0))
        .with_resizable(false)
        .with_decorations(false)
        .build(&event_loop)
        .expect("Failed to create installer window");

    let hwnd = window.hwnd() as HWND;
    unsafe {
        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark as *const _ as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        let corner: i32 = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &corner as *const _ as *const _,
            std::mem::size_of::<i32>() as u32,
        );
    }

    let ipc_proxy = proxy.clone();
    let webview = WebViewBuilder::new()
        .with_html(INSTALLER_HTML)
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(InstallerEvent::Ipc(req.into_body()));
        })
        .build(&window)
        .expect("Failed to build installer WebView2");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,

            Event::UserEvent(InstallerEvent::Dispatch(name, payload)) => {
                let s = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string());
                let js = format!(
                    "window.__installerReceive && window.__installerReceive({:?}, {});",
                    name, s
                );
                let _ = webview.evaluate_script(&js);
            }

            Event::UserEvent(InstallerEvent::Ipc(raw)) => {
                let Ok(cmd) = serde_json::from_str::<IpcCmd>(&raw) else {
                    return;
                };
                match cmd {
                    IpcCmd::Scan => {
                        let p = proxy.clone();
                        thread::spawn(move || {
                            let report = scanner::scan_system();
                            let _ = p.send_event(InstallerEvent::Dispatch(
                                "scan_result".into(),
                                serde_json::to_value(report).unwrap_or_default(),
                            ));
                        });
                    }
                    IpcCmd::BrowseFolder { initial } => {
                        let p = proxy.clone();
                        thread::spawn(move || {
                            if let Some(folder) = install::browse_folder(&initial) {
                                let _ = p.send_event(InstallerEvent::Dispatch(
                                    "folder_selected".into(),
                                    json!({ "path": folder }),
                                ));
                            }
                        });
                    }
                    IpcCmd::InstallDeps { winget_ids } => {
                        let p = proxy.clone();
                        thread::spawn(move || {
                            for id in winget_ids {
                                let p_log = p.clone();
                                if let Err(err) =
                                    install::install_winget_package(&id, move |line| {
                                        let _ = p_log.send_event(InstallerEvent::Dispatch(
                                            "dep_log".into(),
                                            json!({ "line": line }),
                                        ));
                                    })
                                {
                                    let _ = p.send_event(InstallerEvent::Dispatch(
                                        "dep_log".into(),
                                        json!({ "line": format!("✗ {}", err) }),
                                    ));
                                }
                            }
                            let _ = p.send_event(InstallerEvent::Dispatch(
                                "deps_done".into(),
                                json!({}),
                            ));
                        });
                    }
                    IpcCmd::InstallApp {
                        install_dir,
                        create_desktop,
                        create_start_menu,
                        auto_start,
                        add_path,
                    } => {
                        let p = proxy.clone();
                        thread::spawn(move || {
                            let p_prog = p.clone();
                            let res = install::perform_install(
                                &install_dir,
                                create_desktop,
                                create_start_menu,
                                auto_start,
                                add_path,
                                move |percent, status| {
                                    let _ = p_prog.send_event(InstallerEvent::Dispatch(
                                        "install_progress".into(),
                                        json!({ "percent": percent, "status": status }),
                                    ));
                                },
                            );
                            match res {
                                Ok(exe_path) => {
                                    let _ = p.send_event(InstallerEvent::Dispatch(
                                        "install_done".into(),
                                        json!({ "ok": true, "exe_path": exe_path }),
                                    ));
                                }
                                Err(err) => {
                                    let _ = p.send_event(InstallerEvent::Dispatch(
                                        "install_done".into(),
                                        json!({ "ok": false, "error": err }),
                                    ));
                                }
                            }
                        });
                    }
                    IpcCmd::Launch { exe_path } => {
                        install::launch_installed(&exe_path);
                        *control_flow = ControlFlow::Exit;
                    }
                    IpcCmd::Drag => {
                        let _ = window.drag_window();
                    }
                    IpcCmd::Close => {
                        *control_flow = ControlFlow::Exit;
                    }
                }
            }
            _ => {}
        }
    });
}
