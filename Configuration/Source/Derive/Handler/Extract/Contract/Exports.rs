//! # Derive::Handler::Extract::Contract::Exports: The ARRT export names a handler module answers with.
//!
//! ## Contract
//!
//! - `Const`: The ARRT export names a handler module answers with.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Handler::Extract::Contract`; the parent module owns
//!   the shared contract.

/// The ARRT export names a handler module answers with.
pub(crate) const Const:[&str; 2] = ["Fn", "Route"];
