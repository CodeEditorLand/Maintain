//! # Build::Target: the platform a build targets
//!
//! ## What this is
//!
//! The Tauri target triple of the machine running the build, and the table
//! of triples a release supports.
//!
//! ## Why it exists
//!
//! A sidecar binary is staged under a directory named by the target triple,
//! and Tauri bundles it from there. One triple spelling means the staged
//! path and the bundled path cannot disagree.
//!
//! ## What it refuses
//!
//! - A second triple table: `Architecture::Struct` states each one.
//! - A guessed triple: an unsupported pair panics rather than guessing.
//! - A renamed triple: the strings are Tauri's contract.
//!
//! Schema index: `Target` declares the triple and the platform table.

pub mod Architecture;

pub mod Current;

pub mod Detect;

pub mod Supported;
