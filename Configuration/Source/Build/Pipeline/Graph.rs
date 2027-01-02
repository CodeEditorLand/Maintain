//! # Build::Pipeline::Graph: descriptor validation, stage DAG order, plan and
//! affected selection
//!
//! ## Contract
//!
//! - `Validate_Descriptors::Fn`: validate that the descriptor table is
//!   internally consistent.
//! - `Visit_Stage::Fn`: cycle/order visit helper for topological ordering.
//! - `Order_Stages::Fn`: deterministic topological order over selected stages.
//! - `Plan::Fn`: plan the stages for one named `Selection::Enum`.
//! - `Affected::Fn`: match changed paths to producers and transitive
//!   dependents.
//!
//! ## Limits
//!
//! - Barrel only: no items, no `pub use` re-exports.

pub mod Validate_Descriptors;

pub mod Visit_Stage;

pub mod Order_Stages;

pub mod Plan;

pub mod Affected;
