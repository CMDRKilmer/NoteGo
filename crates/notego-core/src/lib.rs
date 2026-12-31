//! Platform-independent core for NoteGo.
//!
//! This crate must never depend on Tauri. All business logic lives here and is
//! unit-testable on its own; feature modules (vault, parser, index, sync, ...)
//! are added by later tasks.

#![forbid(unsafe_code)]

/// Name reported to the shell and frontend.
pub const CORE_NAME: &str = "notego-core";

/// Version of this crate.
pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Version of the shell <-> core contract, bumped on breaking changes.
pub const PROTOCOL_VERSION: u32 = 1;

/// Metadata about the core library exposed through IPC for the skeleton.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub protocol: u32,
}

/// Returns static metadata about the core library.
#[must_use]
pub fn info() -> CoreInfo {
    CoreInfo {
        name: CORE_NAME,
        version: CORE_VERSION,
        protocol: PROTOCOL_VERSION,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_reports_package_version() {
        let info = info();
        assert_eq!(info.name, CORE_NAME);
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(info.protocol, PROTOCOL_VERSION);
    }
}
