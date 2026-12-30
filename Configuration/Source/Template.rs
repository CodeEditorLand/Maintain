//! # Template: an Element's exported template, rendered by Topcoat
//!
//! ## Contract
//!
//! - `MUST` feed every Element's exported template the one model shape
//!   `Model::Struct` and render it through `Render::Fn`.
//! - Refuses a template read at run time from a string: Rust templates are
//!   compiled through `view!`, so a slot the model does not carry is a compile
//!   error (mechanism: `view!` macro).
//! - Refuses a write when the bytes already match: `Run` skips
//!   `Runtime::Project::Fn` and reports `skipped` (mechanism: `match` on the
//!   compared text).
//! - Refuses a second layout: `Index` is the one layout the index targets share
//!   (mechanism: single module).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Index`, `Model`, `Registry`,
//!   `Render` and `Run` own the layout, values, collection, rendering and
//!   write.
//!
//! Schema index: `Template` declares the template context of the crate.

pub mod Index;

pub mod CargoConfig;

pub mod Docs;

pub mod Model;

pub mod NPMrc;

pub mod Profiles;

pub mod Registry;

pub mod Render;

pub mod TsconfigCheck;

pub mod Run;

pub mod Stage;
