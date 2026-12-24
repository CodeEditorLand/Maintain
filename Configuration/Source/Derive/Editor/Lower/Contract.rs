//! # Derive::Editor::Lower::Contract: the refusal, scope and literal contract
//!
//! ## Contract
//!
//! - `Schema index`: declares `Number`, `Refusal`, `Scope`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Number;

pub mod Refusal;

pub mod Scope;
