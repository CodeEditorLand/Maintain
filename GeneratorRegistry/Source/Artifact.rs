//! # GeneratorRegistry::Artifact: extra generated artifact rows and their committed table
//!
//! ## Contract
//!
//! - Declares the `Artifact` family leaves; consumers use path-qualified names
//!   such as `Module::Item::Fn` through the declared `pub mod` children.
//!
//! ## Limits
//!
//! - Barrel only: no items, no `pub use` re-exports.

pub mod Extra_Artifact;

pub mod Other_Artifacts;
