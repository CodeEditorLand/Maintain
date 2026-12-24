//! # Derive::SkyChannel::Extract::Listen::TypeScriptCollector: The OXC visitor that collects listener uses.
//!
//! ## Contract
//!
//! - `Struct`: the OXC visitor that collects listener uses.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Listen`; the parent module owns
//!   the shared contract.

/// The OXC visitor that collects listener uses.
pub(crate) struct Struct<'a> {
	/// The event table that resolves a `SkyEvent.<Variant>` reference.
	pub(crate) Events:&'a [Event::Struct],

	/// The repository-relative file the uses were read from.
	pub(crate) File:&'a str,

	/// The listener uses found, in source order.
	pub(crate) Found:Vec<Listen::Struct>,
}

#[path = "TypeScriptCollector/ImplVisit.rs"]
pub mod ImplVisit;

use crate::Derive::Channel::Project::Event;
use crate::Derive::SkyChannel::Project::Listen;
