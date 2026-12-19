//! # Derive: one upstream module into the behavioural IR
//!
//! ## Contract
//!
//! - `Schema index`: declares the projection context `Channel`, `Command`,
//!   `Editor`, `Diff`, `IPC`, `Registration`, `Run`, `Runtime` and `Track`.
//! - `MUST` every projection hand over owned facts that outlive the parse;
//!   `Editor::Parse` owns the OXC arena for one call.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Editor` owns the parse,
//!   extraction and lowering, and `Run` owns the end-to-end verb body and the
//!   plan write.
//! - Does not parse or lower anything itself.
//!
//! Schema index: `Derive` declares the projection context of the crate.

pub mod Channel;

pub mod Command;

pub mod Editor;

pub mod Diff;

pub mod IPC;

pub mod Registration;

pub mod Run;

pub mod Runtime;

pub mod Track;
