//! # DeriveTransport::Transport::Policy::Claim::ClaimPattern: The classification reason for a pattern effect claim.
//!
//! ## Contract
//!
//! - `Const`: the classification reason for a `Prefix`, `Suffix` or `Gate`
//!   effect claim that cannot name one transport row.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Policy::Claim`; the parent module
//!   owns the shared contract.

/// The classification reason for a pattern effect claim.
pub const Const: &str = "ClaimPattern";
