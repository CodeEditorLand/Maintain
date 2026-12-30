//! # Format::Rule::Blank::Rust::Support::Rule: the fence rules
//!
//! ## Contract
//!
//! - Declares `Attribute`, `Keep`, `Local`, `Macro`, `Module` and `Use`: the
//!   fences that keep a blank line off their lines and the path guard.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its rule.

pub(in crate::Rule::Blank::Rust) mod Attribute;

pub(in crate::Rule::Blank::Rust) mod Keep;

pub(in crate::Rule::Blank::Rust) mod Local;

pub(in crate::Rule::Blank::Rust) mod Macro;

pub(in crate::Rule::Blank::Rust) mod Module;

pub(in crate::Rule::Blank::Rust) mod Use;
