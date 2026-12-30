//! # DeriveSkyChannel::SkyChannel: one `sky://` channel and the sides that use it
//!
//! ## Contract
//!
//! - `Schema index`: declares `Extract` (the Rust emit-call reader, the
//!   `...::<Module>::Fn` helper reader and resolver, the TypeScript listener
//!   reader and the join) and `Project` (the records).
//! - `MUST` every channel name come from a parsed call site or the
//!   `DefineSkyEvents!` table, never from a regex over the file text
//!   (mechanism: `syn` and OXC visitors in `Extract`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Extract` owns the parse and
//!   `Project` owns the records.
//!
//! Schema index: `SkyChannel` declares the extraction and its records.

#[path = "SkyChannel/Extract.rs"]
pub mod Extract;

#[path = "SkyChannel/Project.rs"]
pub mod Project;

pub mod Constants;

pub mod Rows;

mod Support;
