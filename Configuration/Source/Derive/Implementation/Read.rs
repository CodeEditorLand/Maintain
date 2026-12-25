//! # Derive::Implementation::Read: the implementation ledger readers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Json`, `JsonArray`, `JsonValue`, `Quoted`,
//!   `Read`, `Section`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Read/Json.rs"]
pub mod Json;

#[path = "Read/JsonArray.rs"]
pub mod JsonArray;

#[path = "Read/JsonValue.rs"]
pub mod JsonValue;

#[path = "Read/Quoted.rs"]
pub mod Quoted;

#[path = "Read/Read.rs"]
pub mod Read;

#[path = "Read/Section.rs"]
pub mod Section;
