//! # Derive::Relay::Source: the relay source tables
//!
//! ## Contract
//!
//! - `Schema index`: declares `Channel`, `Claims`, `MainContext`, `Routes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Channel;

pub mod Claims;

pub mod MainContext;

pub mod Routes;
