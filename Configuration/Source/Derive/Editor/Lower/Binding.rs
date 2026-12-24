//! # Derive::Editor::Lower::Binding: the binding and declaration lowering
//!
//! ## Contract
//!
//! - `Schema index`: declares `Assigned_`, `Bind`, `Declared`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Assigned_;

pub mod Bind;

pub mod Declared;
