use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

/// Emitted once the Rust shell has finished setup.
#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub struct AppReady {
    pub core_version: String,
}
