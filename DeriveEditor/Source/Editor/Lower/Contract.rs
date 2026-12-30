//! # DeriveEditor::Editor::Lower::Contract: the refusal, scope and literal contract
//!
//! ## Contract
//!
//! - `Schema index`: declares `Number`, `Refusal`, `Scope`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Contract/Number.rs"]
pub mod Number;

#[path = "Contract/Refusal.rs"]
pub mod Refusal;

#[path = "Contract/Scope.rs"]
pub mod Scope;
