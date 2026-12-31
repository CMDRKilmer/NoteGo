use specta_typescript::Typescript;
use tauri_specta::Event as _;
use tauri_specta::{collect_commands, collect_events, Builder};

mod commands;
mod events;

use commands::core_info;
use events::AppReady;

/// Label of the application main window; capabilities reference this label.
const MAIN_WINDOW_LABEL: &str = "main";

/// Builds the typed IPC contract shared by the Tauri app and the bindings generator.
pub fn builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![core_info])
        .events(collect_events![AppReady])
}

/// Default output path for the generated frontend bindings.
#[must_use]
pub fn default_bindings_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/bindings.ts")
}

/// Writes the generated TypeScript bindings to `path`.
pub fn export_bindings(builder: &Builder<tauri::Wry>, path: &std::path::Path) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("failed to create bindings directory");
    }
    builder
        .export(Typescript::default(), path)
        .expect("failed to export TypeScript bindings");
}

fn create_main_window(app: &tauri::App) -> tauri::Result<()> {
    let window_config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == MAIN_WINDOW_LABEL)
        .cloned()
        .expect("missing main window configuration");

    let window = tauri::WebviewWindowBuilder::from_config(app.handle(), &window_config)?;

    // Some restricted environments (sandboxed CI, locked-down profiles) cannot write to
    // %LOCALAPPDATA%, which makes WebView2 creation fail with "access denied". Allow
    // redirecting the WebView2 data directory without changing the default behavior.
    #[cfg(windows)]
    let window = match std::env::var_os("NOTEGO_WEBVIEW_DATA_DIR") {
        Some(dir) => window.data_directory(std::path::PathBuf::from(dir)),
        None => window,
    };

    window.build()?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = builder();

    // Keep bindings fresh during local development; CI checks the committed file.
    #[cfg(debug_assertions)]
    export_bindings(&builder, &default_bindings_path());

    tauri::Builder::default()
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            create_main_window(app)?;
            builder.mount_events(app)?;
            AppReady {
                core_version: notego_core::CORE_VERSION.to_owned(),
            }
            .emit(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running NoteGo");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_exports_commands_and_events() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../target")
            .join(format!("notego-bindings-{}.ts", std::process::id()));
        export_bindings(&builder(), &path);
        let content = std::fs::read_to_string(&path).expect("bindings file should exist");
        let _ = std::fs::remove_file(&path);
        assert!(content.contains("coreInfo"), "missing command binding");
        assert!(content.contains("appReady"), "missing event binding");
    }
}
