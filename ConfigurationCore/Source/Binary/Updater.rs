//! # ConfigurationCore::Binary::Updater: the in-app updater settings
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
//! - Does not verify a release signature itself: the public key is a declared
//!   value, and the Ed25519 verification happens in Tauri at install time.
//!   `Script::Release::Updater` requires `enabled: true` and a non-empty
//!   `pubkey`, checks each `.sig` is a minisign signature box whose key id
//!   matches that `pubkey` before signing artefacts and writing/publishing the
//!   manifest, and `Build::Driver::Export` checks the manifest structure when
//!   `enabled` is true with a pubkey.
//! - Does not supply a default: an absent field deserialises to `None`.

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

use serde::Deserialize;
