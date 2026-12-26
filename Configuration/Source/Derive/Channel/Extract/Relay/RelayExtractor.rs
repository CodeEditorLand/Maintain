//! # Derive::Channel::Extract::Relay::RelayExtractor: The relay selection pass.
//!
//! ## Contract
//!
//! - `Struct`: the relay selection pass.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Channel::Extract::Relay`; the parent module owns the
//!   shared contract.

/// The relay selection pass.
pub(crate) struct Struct<'a> {

	/// The event table that turns a variant name into its wire string.
	pub(crate) Events:&'a [Event::Struct],
}

#[path = "RelayExtractor/ImplVisit.rs"]
pub mod ImplVisit;

use crate::Derive::Channel::Project::Event;
