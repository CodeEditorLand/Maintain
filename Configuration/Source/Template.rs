//! # Template: an Element's exported template, rendered by Topcoat
//!
//! ## Contract
//!
//! - `MUST` feed every Element's exported template the one model shape
//!   `TemplateCore::Model::TemplateCoreModelRow` and render it through
//!   `TemplateCore::Render::Fn`.
//! - Refuses a template read at run time from a string: Rust templates are
//!   compiled through `view!`, so a slot the model does not carry is a compile
//!   error (mechanism: `view!` macro).
//! - Refuses a write when the bytes already match: `Run` skips
//!   `Runtime::Project::Fn` and reports `skipped` (mechanism: `match` on the
//!   compared text).
//! - Refuses a second layout: `TemplateCore::Index` is the one layout the index
//!   targets share (mechanism: single module).
//! - `MUST` keep only the Maintain-owned template contexts (`Docs`, `Profiles`,
//!   `Registry`, `Run`) here; the pure primitives (`Stage`, `CargoConfig`,
//!   `TsconfigCheck`, `NPMrc`, `Index`, `Render`, `Model`) live in the lower
//!   `TemplateCore` leaf crate (`::TemplateCore::<Child>`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Profiles`, `Docs`, `Registry`,
//!   `Run` and `TemplateCore` own the layout, values, collection, rendering and
//!   write.
//!
//! Schema index: `Template` declares the template context of the crate.

pub mod Docs;

pub mod EnvironmentLayerDescriptor;

pub mod Profiles;

pub mod Registry;

pub mod Run;

#[cfg(test)]
mod Tests;
