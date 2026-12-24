//! # Derive::Editor::Lower::Expression: the expression lowering
//!
//! ## Contract
//!
//! - `Schema index`: declares `Binary_`, `Coerce`, `Combine`, `Construct`, `Promote`, `Record`, `Template_`, `Unary_`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Binary_;

pub mod Coerce;

pub mod Combine;

pub mod Construct;

pub mod Promote;

pub mod Record;

pub mod Template_;

pub mod Unary_;
