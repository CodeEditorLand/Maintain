//! # DeriveSkyChannel::SkyChannel::Extract::Listen::TypeScriptExtractor: The one selection pass over a parsed TypeScript module.
//!
//! ## Contract
//!
//! - `ListenTypeScriptExtractor`: the one selection pass over a parsed
//!   TypeScript module.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Listen`; the parent
//!   module owns the shared contract.

/// The one selection pass over a parsed TypeScript module.
pub struct ListenTypeScriptExtractor<'a> {
	/// The event table that resolves a `SkyEvent.<Variant>` reference.
	pub Events: &'a [Event::ProjectEventRow],

	/// The repository-relative file the uses were read from.
	pub File: &'a str,
}

#[path = "TypeScriptExtractor/ImplVisit.rs"]
pub mod ImplVisit;

use ::DeriveChannel::Channel::Project::Event;
