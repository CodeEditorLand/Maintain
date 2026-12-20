//! # Configuration::Binary::Sign::Windows: the Windows signing settings
//!
//! ## Contract
//!
//! - `Struct`: the Windows signing settings: `Certificate`, `TimestampServer`
//!   and `TsaCanOnlyAccessURLs`, all optional.
//! - `MUST` pin the serde keys to the shipped spellings `certificate`,
//!   `timestamp_server` and `tsa_can_only_access_urls` (mechanism:
//!   `#[serde(rename = "...")]`).
//!
//! ## Limits
//!
//! - Does not carry a password: `Certificate` is a path, not a secret.
//! - Does not enforce the timestamp authority's host list: the field bounds
//!   what may be reached only when a reader applies it.
//! - Does not supply a default: an absent field deserialises to `None`.

use serde::Deserialize;

/// The Windows signing settings.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {

	/// The path of the signing certificate.
	#[serde(rename = "certificate")]
	pub Certificate:Option<String>,

	/// The timestamp server the signature is dated by.
	#[serde(rename = "timestamp_server")]
	pub TimestampServer:Option<String>,

	/// The URLs the timestamp authority may reach.
	#[serde(rename = "tsa_can_only_access_urls")]
	pub TsaCanOnlyAccessURLs:Option<Vec<String>>,
}
