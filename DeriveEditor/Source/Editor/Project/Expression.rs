//! # DeriveEditor::Editor::Project::Expression: the behavioural IR expressions and operators
//!
//! ## Contract
//!
//! - `Schema index`: declares `Arithmetic`, `Comparison`, `Expression`,
//!   `Instruction`, `Intrinsic`, `Logic`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Expression/Arithmetic.rs"]
pub mod Arithmetic;

#[path = "Expression/Comparison.rs"]
pub mod Comparison;

#[path = "Expression/Expression.rs"]
pub mod Expression;

#[path = "Expression/Instruction.rs"]
pub mod Instruction;

#[path = "Expression/Intrinsic.rs"]
pub mod Intrinsic;

#[path = "Expression/Logic.rs"]
pub mod Logic;
