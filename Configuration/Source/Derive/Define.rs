//! # Derive::Define: the build-time define vocabulary read as data
//!
//! ## Contract
//!
//! - `Schema index`: declares `Extract` (the constant reader) and `Project`
//!   (the row record).
//! - `MUST` the `Table` constant in `Common/.../Build/Define.rs` be the single
//!   authority for the define vocabulary: `Extract` reads the initialiser and
//!   consumers render from the rows (mechanism: `Extract::Fn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Extract` owns the parse and
//!   `Project` owns the record.
//!
//! Schema index: `Define` declares the extraction and its record.

#[path = "Define/Extract.rs"]
pub mod Extract;

#[path = "Define/Project.rs"]
pub mod Project;
