//! # Derive::Reverse::Sender::Scan::Mountain: the Mountain source tree the sender scan reads.
//!
//! ## Contract
//!
//! - `Const`: the Mountain source tree the sender scan reads.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Sender::Scan`; the parent module owns the
//!   shared contract.

/// The Mountain source tree the sender scan reads.
pub(crate) const Const:&str = "Element/Mountain/Configuration/Source";
