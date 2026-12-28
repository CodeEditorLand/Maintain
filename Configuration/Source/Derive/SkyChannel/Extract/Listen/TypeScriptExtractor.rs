//! # Derive::SkyChannel::Extract::Listen::TypeScriptExtractor: The one selection pass over a parsed TypeScript module.
//!
//! ## Contract
//!
//! - `Struct`: the one selection pass over a parsed TypeScript module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Listen`; the parent module owns
//!   the shared contract.

/// The one selection pass over a parsed TypeScript module.
pub(crate) struct Struct<'a> {

	/// The event table that resolves a `SkyEvent.<Variant>` reference.
	pub(crate) Events:&'a [Event::Struct],

	/// The repository-relative file the uses were read from.
	pub(crate) File:&'a str,
}

#[path = "TypeScriptExtractor/ImplVisit.rs"]
pub mod ImplVisit;

use crate::Derive::Channel::Project::Event;
