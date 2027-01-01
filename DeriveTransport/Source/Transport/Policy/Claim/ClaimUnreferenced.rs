//! # DeriveTransport::Transport::Policy::Claim::ClaimUnreferenced: The classification reason for an exact effect claim with no manifest row.
//!
//! ## Contract
//!
//! - `Const`: the classification reason for an `Exact` effect claim that names
//!   no manifest row.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Policy::Claim`; the parent module
//!   owns the shared contract.

/// The classification reason for an exact effect claim with no manifest row.
pub const Const: &str = "ClaimWithoutTransportRow";
