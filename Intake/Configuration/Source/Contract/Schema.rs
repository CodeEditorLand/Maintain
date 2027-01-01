//! # Intake::Contract::Schema: the protocol identity every record carries
//!
//! ## Contract
//!
//! - `Const:&str`: the protocol identity every record carries.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Contract`; the parent module owns the shared
//!   contract.

/// The protocol identity every record carries.
pub const Const: &str = "Land.Construction.Exchange/1";
