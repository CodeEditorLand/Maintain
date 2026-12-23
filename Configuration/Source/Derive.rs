//! # Derive: one upstream module into the behavioural IR
//!
//! ## Contract
//!
//! - `Schema index`: declares the projection context `Channel`, `Command`,
//!   `DTO`, `Define`, `Discard`, `Editor`, `Diff`, `Handler`, `IPC`,
//!   `Implementation`, `Provider`, `Registration`, `Relay`, `Reverse`, `Run`,
//!   `Runtime`, `SkyChannel`, `Stub`, `Table`, `Track` and `Transport`.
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

pub mod DTO;

pub mod Define;

pub mod Discard;

pub mod Editor;

pub mod Diff;

pub mod Handler;

pub mod Implementation;

pub mod IPC;

pub mod Provider;

pub mod Registration;

pub mod Relay;

pub mod Reverse;

pub mod Run;

pub mod Runtime;

pub mod SkyChannel;

pub mod Stub;

pub mod Table;

pub mod Track;

pub mod Transport;
