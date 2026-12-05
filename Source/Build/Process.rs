
//! # Build::Process: the build transaction
//!
//! ## What this is
//!
//! The orchestration that renames the product, edits the three
//! configuration files, stages the Node.js sidecar, runs the command, and
//! restores every file it touched.
//!
//! ## Why it exists
//!
//! The steps are ordered and each one depends on the previous: the product
//! name decides the manifest edit, the manifest edit decides the version
//! read, and the version read decides the Tauri rewrite. Keeping them in one
//! function makes that order the only order.
//!
//! ## What it refuses
//!
//! - A second guard: each file it edits has exactly one.
//! - A silent partial build: the first failure propagates and the guards
//!   restore.
//! - A guessed command: the caller states it.
//!
//! Schema index: `Process` declares the build transaction.

pub mod Run;
