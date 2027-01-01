//! # Test::Identity::Contract::Support::Case: One schema-2 case as the file states it.

/// One schema-2 case as the file states it.
#[derive(Deserialize)]
pub(crate) struct SupportCaseRow {
	/// The case's name, used only in a failure message.
	pub(crate) Name: String,

	/// The record the case is derived from.
	pub(crate) Identity: Identity::IdentityIdentity,

	/// The canonical bytes under each profile.
	pub(crate) Canonical: crate::Support::Text::SupportTextRow,

	/// The full build key under each profile.
	pub(crate) Build: crate::Support::Key::SupportKeyRow,
}

use serde::Deserialize;
