//! # Configuration::Binary::Updater: the in-app updater settings
//!
//! ## Contract
//!
//! - `Struct`: the in-app updater settings: `Enabled`, `Endpoints` and
//!   `Pubkey`, all optional.
//! - `MUST` pin the serde keys to the shipped spellings `enabled`, `endpoints`
//!   and `pubkey` (mechanism: `#[serde(rename = "...")]`).
//!
//! ## Limits
//!
//! - Does not verify a release signature: the public key is a declared value,
//!   not an enforced check.
//! - Does not supply a default: an absent field deserialises to `None`.

use serde::Deserialize;

/// The in-app updater settings.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {

	/// Whether the product updates itself.
	#[serde(rename = "enabled")]
	pub Enabled:Option<bool>,

	/// The endpoints the updater asks for a release.
	#[serde(rename = "endpoints")]
	pub Endpoints:Option<Vec<String>>,

	/// The public key a release must be signed with.
	#[serde(rename = "pubkey")]
	pub Pubkey:Option<String>,
}
