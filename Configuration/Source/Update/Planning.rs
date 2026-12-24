//! # Update::Planning: everything one update run decides, before it moves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Plan` (the plan and its model), `Refuse` (the
//!   refusal rule) and `Workspace` (whether a manifest owns a Cargo
//!   workspace).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Plan;

pub mod Refuse;

pub mod Workspace;
