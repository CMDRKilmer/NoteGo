use serde::{Deserialize, Serialize};
use specta::Type;

/// Snapshot of the core library returned by the `core_info` command.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct CoreInfo {
    pub name: String,
    pub version: String,
    pub protocol: u32,
}

#[tauri::command]
#[must_use]
pub fn core_info() -> CoreInfo {
    let info = notego_core::info();
    CoreInfo {
        name: info.name.to_owned(),
        version: info.version.to_owned(),
        protocol: info.protocol,
    }
}
