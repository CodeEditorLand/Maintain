//! # Script::Release: the scripts that sign and publish a release
//!
//! ## Contract
//!
//! - `Schema index`: declares `Notarize` (notarize and staple the built macOS
//!   bundle), `Sign` (sign the built Tauri bundle on each host) and `Updater`
//!   (sign the updater artefacts and write the update manifest).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Notarize;

pub mod Sign;

pub mod Updater;
