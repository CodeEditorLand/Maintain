//! # Build::Contract::Target: the platform a build targets
//!
//! ## Contract
//!
//! - Declares the children of the target platform: `Architecture`, `Current`,
//!   `Detect`, `Node` and `Supported`.
//! - `MUST` each target triple is stated once and keeps Tauri's spelling.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only schema index; the children own the
//!   platform table and detection.
//!
//! Schema index: `Target` declares the triple and the platform table.

pub mod Architecture;

pub mod Current;

pub mod Detect;

pub mod Node;

pub mod Supported;
