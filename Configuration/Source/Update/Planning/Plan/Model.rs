//! # Update::Planning::Plan::Model: what one update plan is made of
//!
//! ## Contract
//!
//! - `Schema index`: declares `Action` (one thing an update run will do),
//!   `Intent` (which pass a plan serves), `Note` (something a reader is owed)
//!   and `Refusal` (one entry the pass saw and did not touch).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Action;

pub mod Intent;

pub mod Note;

pub mod Refusal;
