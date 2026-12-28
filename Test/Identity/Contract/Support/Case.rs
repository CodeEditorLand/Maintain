//! # Test::Identity::Contract::Support::Case: One schema-2 case as the file states it.

/// One schema-2 case as the file states it.
#[derive(Deserialize)]
pub(crate) struct Struct {

	/// The case's name, used only in a failure message.
	pub(crate) Name:String,

	/// The record the case is derived from.
	pub(crate) Identity:Identity::Struct,

	/// The canonical bytes under each profile.
	pub(crate) Canonical:crate::Support::Text::Struct,

	/// The full build key under each profile.
	pub(crate) Build:crate::Support::Key::Struct,
}

use serde::Deserialize;
