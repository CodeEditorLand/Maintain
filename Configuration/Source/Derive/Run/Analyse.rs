//! # Derive::Run::Analyse: the type closure and reachability analysis
//!
//! ## Contract
//!
//! - `Schema index`: declares `Bare`, `Closure`, `Named`, `Value_`, `Walk`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Bare;

pub mod Closure;

pub mod Named;

pub mod Value_;

pub mod Walk;
