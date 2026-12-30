//! # DeriveEditor::Editor::Lower::Expression: the expression lowering
//!
//! ## Contract
//!
//! - `Schema index`: declares `Binary_`, `Coerce`, `Combine`, `Construct`,
//!   `Promote`, `Record`, `Template_`, `Unary_`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Expression/Binary_.rs"]
pub mod Binary_;

#[path = "Expression/Coerce.rs"]
pub mod Coerce;

#[path = "Expression/Combine.rs"]
pub mod Combine;

#[path = "Expression/Construct.rs"]
pub mod Construct;

#[path = "Expression/Promote.rs"]
pub mod Promote;

#[path = "Expression/Record.rs"]
pub mod Record;

#[path = "Expression/Template_.rs"]
pub mod Template_;

#[path = "Expression/Unary_.rs"]
pub mod Unary_;
