
//! # Configuration::Binary::Sign::Windows: the Windows signing settings
//!
//! ## What this is
//!
//! The certificate path, the timestamp server, and the URLs the timestamp
//! authority may reach.
//!
//! ## Why it exists
//!
//! A Windows signature without a timestamp expires with the certificate, and
//! a timestamp call to an unexpected host is a supply-chain surprise. Naming
//! both here makes each one a decision a maintainer can read.
//!
//! ## What it refuses
//!
//! - A password: the certificate path is a path, not a secret.
//! - A derived key: every field pins the shipped spelling, including
//!   `timestamp_server`.
//! - An unrestricted authority: the URL list bounds what may be reached.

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
	pub TsaCanOnlyAccessUrls:Option<Vec<String>>,
}
