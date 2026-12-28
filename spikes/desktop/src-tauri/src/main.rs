#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

use std::process::Command;

use tauri::{Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

fn require_main_window(window: &WebviewWindow) -> Result<(), String> {
    if window.label() != "main" {
        return Err("unrecognized host trial sender".into());
    }
    Ok(())
}

#[tauri::command]
async fn enumerate(window: WebviewWindow) -> Result<String, String> {
    require_main_window(&window)?;
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let probe = executable.with_file_name(format!("aeondj-diagnostic{}", std::env::consts::EXE_SUFFIX));
    tauri::async_runtime::spawn_blocking(move || {
        let mut command = Command::new(probe);
        command.arg("--json");
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let output = command.output().map_err(|error| error.kind().to_string())?;
        if !output.status.success() {
            return Err("native probe exited unsuccessfully".to_owned());
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    })
    .await
    .map_err(|_| "native probe task failed".to_owned())?
}

#[tauri::command]
async fn open_visuals(window: WebviewWindow, app: tauri::AppHandle) -> Result<(), String> {
    require_main_window(&window)?;
    if let Some(visuals) = app.get_webview_window("visuals") {
        return visuals.set_focus().map_err(|error| error.to_string());
    }
    WebviewWindowBuilder::new(&app, "visuals", WebviewUrl::App("visuals.html".into()))
        .title("AeonDJ render workload")
        .inner_size(800.0, 560.0)
        .build()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![enumerate, open_visuals])
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                window.app_handle().exit(0);
            }
        })
        .run(tauri::generate_context!())
        .expect("launch AeonDJ host trial");
}
