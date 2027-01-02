//! # ValidateModel::Parse::TOML: TOML parsing and Cargo feature-table helpers
//!
//! ## Contract
//!
//! - `TOML` parses TOML text with the `toml` crate; `Get_Path` reads a dotted
//!   path and `TOML_Str` reads one optional string entry.
//! - `Feature_Table` maps a parsed Cargo manifest's `[features]` table to
//!   name -> items; `Split_Csv` splits a comma-separated feature string.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

// ---------------------------------------------------------------------------
// TOML and JSON helpers
// ---------------------------------------------------------------------------

pub mod TOML;
pub mod Get_Path;
pub mod TOML_Str;
pub mod Feature_Table;
pub mod Split_Csv;
