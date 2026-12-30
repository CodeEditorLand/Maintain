//! # DeriveEditor::Editor::Lower::Binding: the binding and declaration lowering
//!
//! ## Contract
//!
//! - `Schema index`: declares `Assigned_`, `Bind`, `Declared`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Binding/Assigned_.rs"]
pub mod Assigned_;

#[path = "Binding/Bind.rs"]
pub mod Bind;

#[path = "Binding/Declared.rs"]
pub mod Declared;
