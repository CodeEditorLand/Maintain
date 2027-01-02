//! # GeneratorRegistry::Emission: generation-emission exemption and baseline rows, patterns, kinds and tables
//!
//! ## Contract
//!
//! - Declares the `Emission` family leaves; consumers use path-qualified names
//!   such as `Module::Item::Fn` through the declared `pub mod` children.
//!
//! ## Limits
//!
//! - Barrel only: no items, no `pub use` re-exports.

pub mod Emission_Baseline;

pub mod Emission_Baselines;

pub mod Emission_Exemption;

pub mod Emission_Exemptions;

pub mod Emission_Kind;

pub mod Emission_Pattern;
