//! # Performance::Metrics::Budget::Support: private projection helpers for the budget leaves
//!
//! ## Contract
//!
//! - `Evaluation_JSON`, `Layout_Sum`, `Row_JSON`, `Stage_Prefix_Misses`, `Stage_Sum`
//!   and `Why_Count`: private helper leaves shared by the budget value and verdict
//!   projections.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub(crate) mod Evaluation_JSON;

pub(crate) mod Layout_Sum;

pub(crate) mod Row_JSON;

pub(crate) mod Stage_Prefix_Misses;

pub(crate) mod Stage_Sum;

pub(crate) mod Why_Count;
