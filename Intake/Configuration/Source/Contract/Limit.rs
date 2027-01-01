//! # Intake::Contract::Limit: the largest request or reply
//!
//! ## Contract
//!
//! - `Const:usize`: the largest request or reply this client will send or
//!   accept.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Contract`; the parent module owns the shared
//!   contract.

/// The largest request or reply this client will send or accept.
pub const Const: usize = 16 * 1024 * 1024;
