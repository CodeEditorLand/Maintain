//! # DeriveChannel::Channel::Extract::Relay::RelayExtractor: The relay selection pass.
//!
//! ## Contract
//!
//! - `RelayRelayExtractor`: the relay selection pass.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::Relay`; the parent module
//!   owns the shared contract.

/// The relay selection pass.
pub struct RelayRelayExtractor<'a> {
	/// The event table that turns a variant name into its wire string.
	pub Events: &'a [Event::ProjectEventRow],
}

#[path = "RelayExtractor/ImplVisit.rs"]
pub mod ImplVisit;

use crate::Channel::Project::Event;
