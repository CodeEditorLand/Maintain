//! # Format::Rule::Blank::Rust::Use: The `use` fence: a `use { ... }` block is one statement.
//!
//! ## Contract
//!
//! - `Module`: The `use` fence: a `use { ... }` block is one statement.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust`; the parent module owns the shared
//!   contract.

pub mod Step;

mod Open;

mod Count;
