//! # Derive::Editor::Lower::Operator: the operator and call lowering
//!
//! ## Contract
//!
//! - `Schema index`: declares `Argument_`, `Call_`, `Compare`, `Integer`, `Intrinsic_`, `Logic_`, `Method_`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Argument_;

pub mod Call_;

pub mod Compare;

pub mod Integer;

pub mod Intrinsic_;

pub mod Logic_;

pub mod Method_;
