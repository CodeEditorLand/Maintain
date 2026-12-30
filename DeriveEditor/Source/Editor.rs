//! # DeriveEditor::Editor: the editor primitive projection
//!
//! ## Contract
//!
//! - `Schema index`: declares `Parse` (arena and parse boundary), `Extract`
//!   (selection and IR construction), `Lower` (body lowering) and `Project`
//!   (the owned schema).
//! - `MUST` keep the parsed program inside `Parse`: the visitor returns owned
//!   data and no `'static` program escapes (mechanism: lifetime of
//!   `Parse::Fn`).
//! - `MUST NOT` approximate an unsupported construct in lowering: it is
//!   recorded as an `Unsupported` reason (mechanism: `Refusal`).
//! - `MUST` keep one wire description: `Project` owns the schema (mechanism:
//!   `Project::Schema`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Parse` owns the parse, `Extract`
//!   owns the projection, `Lower` owns the lowering vocabulary and `Project`
//!   owns the records.
//!
//! Schema index: `Editor` declares the editor projection context.

#[path = "Editor/Extract.rs"]
pub mod Extract;

#[path = "Editor/Lower.rs"]
pub mod Lower;

#[path = "Editor/Parse.rs"]
pub mod Parse;

#[path = "Editor/Project.rs"]
pub mod Project;
