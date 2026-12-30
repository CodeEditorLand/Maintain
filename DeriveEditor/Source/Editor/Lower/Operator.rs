//! # DeriveEditor::Editor::Lower::Operator: the operator and call lowering
//!
//! ## Contract
//!
//! - `Schema index`: declares `Argument_`, `Call_`, `Compare`, `Integer`,
//!   `Intrinsic_`, `Logic_`, `Method_`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Operator/Argument_.rs"]
pub mod Argument_;

#[path = "Operator/Call_.rs"]
pub mod Call_;

#[path = "Operator/Compare.rs"]
pub mod Compare;

#[path = "Operator/Integer.rs"]
pub mod Integer;

#[path = "Operator/Intrinsic_.rs"]
pub mod Intrinsic_;

#[path = "Operator/Logic_.rs"]
pub mod Logic_;

#[path = "Operator/Method_.rs"]
pub mod Method_;
