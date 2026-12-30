//! # Runtime::Host: the portable host directory label
//!
//! ## Contract
//!
//! - `Label::Fn() -> String`: the portable host directory name (`win-x64`,
//!   `linux-x64`, `mac-arm64`, with the other supported host labels) derived
//!   from the shared compile-target `Hosted::Platform::{OS, Arch}` constants.
//! - `MUST` keep one owner for the label: Build package staging, workbench
//!   icons and the scenario runner read this helper instead of repeating the
//!   OS/architecture match.
//!
//! ## Limits
//!
//! - Target identity only; no filesystem or process probe.
//!
//! Schema index: `Host` declares its children and owns no definition.

#[path = "Host/Label.rs"]
pub mod Label;
