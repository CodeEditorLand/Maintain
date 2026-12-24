//! # Derive::Editor::Project::Expression: the behavioural IR expressions and operators
//!
//! ## Contract
//!
//! - `Schema index`: declares `Arithmetic`, `Comparison`, `Expression`, `Instruction`, `Intrinsic`, `Logic`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Arithmetic;

pub mod Comparison;

pub mod Expression;

pub mod Instruction;

pub mod Intrinsic;

pub mod Logic;
