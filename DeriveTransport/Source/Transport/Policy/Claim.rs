//! # DeriveTransport::Transport::Policy::Claim: the classification reasons for effect claims that name no manifest row.
//!
//! ## Contract
//!
//! - `ClaimPattern`: the classification reason for a `Prefix`, `Suffix` or
//!   `Gate` effect claim that cannot name one transport row.
//! - `ClaimUnreferenced`: the classification reason for an `Exact` effect claim
//!   that names no manifest row.
//!
//! ## Limits
//!
//! - Holds spellings only; `DeriveTransport::Transport::Fn::Fn` applies them.
//!
//! Because: the classification reasons are one authored statement shared by the
//! derivation and its tests.

#[path = "Claim/ClaimPattern.rs"]
pub mod ClaimPattern;

#[path = "Claim/ClaimUnreferenced.rs"]
pub mod ClaimUnreferenced;
