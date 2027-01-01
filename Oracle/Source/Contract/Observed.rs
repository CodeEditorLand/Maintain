//! # Oracle::Contract::Observed: what the report observed
//!
//! ## Contract
//!
//! - `Const:&str`: what the report observed, and how far it got.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Contract`; the parent module owns the shared
//!   contract.

/// What the report observed, and how far it got.
pub const Const: &str = "ObservedSyntaxPlusSameFileHeritage";
