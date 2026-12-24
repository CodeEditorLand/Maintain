//! # Intake::Codec: the exchange content-address helpers
//!
//! ## Contract
//!
//! - `Hash::Fn` and `Seal::Fn`: the lowercase SHA-256 hex digest and the
//!   content address of a record.
//!
//! ## Limits
//!
//! - One category router of `Intake`; each leaf owns one function.

pub mod Hash;

pub mod Seal;
