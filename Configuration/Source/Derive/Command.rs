//! # Derive::Command: one upstream module into its registration facts
//!
//! ## Contract
//!
//! - `Schema index`: declares `Extract` (the structural registrar reader) and
//!   `Project` (the registration records).
//! - `MUST` read a command id from the `command.id` property, never from the
//!   first string literal in a registrar call (mechanism: `Extract`'s property
//!   lookup).
//! - Refuses a menu contribution as a command registration: the two are
//!   separate records (mechanism: `Project` types).
//! - Refuses an unresolved registrar call: carried in `Extraction::Unresolved`
//!   rather than guessed (mechanism: `Extraction::Unresolved` field).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Extract` owns the parse and
//!   `Project` owns the records.
//!
//! Schema index: `Command` declares the extraction and its records.

#[path = "Command/Extract.rs"]
pub mod Extract;

#[path = "Command/Project.rs"]
pub mod Project;
