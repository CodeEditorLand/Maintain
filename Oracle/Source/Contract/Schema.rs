//! # Oracle::Contract::Schema: the report's schema name
//!
//! ## Contract
//!
//! - `Const:&str`: the report's schema name; bumped when a consumer must
//!   change.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Contract`; the parent module owns the shared
//!   contract.

/// The report's schema name. Bumped when a consumer must change.
pub const Const: &str = "Maintain.Oracle/2";
