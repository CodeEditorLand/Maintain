//! # Query::Exchange::Contract: the derivation name and the refusal constructor
//!
//! ## Contract
//!
//! - `Derivation::Const`: the derivation name every record this module writes
//!   carries.
//! - `Error::Fn(Cause) -> Enum`: a refusal reason wrapping the display of
//!   `Cause`.
//!
//! ## Limits
//!
//! - Does not classify the refusal; every refusal is `Enum::Refused`.
//!
//! Schema index: `Contract` declares its two leaves.

pub mod Derivation;

pub mod Error;
