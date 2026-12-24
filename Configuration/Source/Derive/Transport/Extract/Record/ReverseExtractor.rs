//! # Derive::Transport::Extract::Record::ReverseExtractor: The reverse route selection pass.
//!
//! ## Contract
//!
//! - `Struct`: the reverse route selection pass.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Extract::Record`; the parent module owns
//!   the shared contract.

/// The reverse route selection pass.
pub(crate) struct Struct;

#[path = "ReverseExtractor/ImplVisit.rs"]
pub mod ImplVisit;
