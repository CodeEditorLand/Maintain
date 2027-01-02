//! # GeneratorRegistry::CLI: CLI verb rows, their kind and the committed CLI verb table
//!
//! ## Contract
//!
//! - Declares the `CLI` family leaves; consumers use path-qualified names
//!   such as `Module::Item::Fn` through the declared `pub mod` children.
//!
//! ## Limits
//!
//! - Barrel only: no items, no `pub use` re-exports.

pub mod CLI_Kind;

pub mod CLI_Verb;

pub mod CLI_Verbs;
