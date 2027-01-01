//! # DeriveSkyChannel::SkyChannel::Extract::Listen::TypeScriptCollector: The OXC visitor that collects listener uses.
//!
//! ## Contract
//!
//! - `ListenTypeScriptCollector`: the OXC visitor that collects listener uses.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Listen`; the parent
//!   module owns the shared contract.

/// The OXC visitor that collects listener uses.
pub struct ListenTypeScriptCollector<'a> {
	/// The event table that resolves a `SkyEvent.<Variant>` reference.
	pub Events: &'a [Event::ProjectEventRow],

	/// The repository-relative file the uses were read from.
	pub File: &'a str,

	/// The listener uses found, in source order.
	pub Found: Vec<Listen::ProjectListen>,
}

#[path = "TypeScriptCollector/ImplVisit.rs"]
pub mod ImplVisit;

use ::DeriveChannel::Channel::Project::Event;

use crate::SkyChannel::Project::Listen;
