//! # Intake::Contract::RequireLimit: the largest `Require` document
//!
//! ## Contract
//!
//! - `Const:usize`: the largest `Require` document a caller may send.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Contract`; the parent module owns the shared
//!   contract.

/// The largest `Require` document a caller may send.
pub const Const: usize = 64 * 1024;
