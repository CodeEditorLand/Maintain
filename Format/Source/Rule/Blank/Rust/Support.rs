//! # Format::Rule::Blank::Rust::Support: private helpers for the Rust blank-line rule
//!
//! ## Contract
//!
//! - Declares the private `Rule` and `Scan` categories that hold the fence
//!   rules and the line scanner `Fn` and `Transform::Fn` use.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its helpers.

pub(super) mod Rule;

pub(super) mod Scan;
