//! # Format::Rule::Blank::Rust::Module: The module fence: a module body opens under its own brace, not a blank.
//!
//! ## Contract
//!
//! - `Module`: The module fence: a module body opens under its own brace, not a
//!   blank.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust`; the parent module owns the shared
//!   contract.

pub mod Open;

mod Visibility;
