//! # ConfigurationCore::Binary::Sign::Windows: the Windows signing settings
//!
//! ## Contract
//!
//! - `SignWindows`: the Windows signing settings: `Certificate`, `Thumbprint`,
//!   `TimestampServer` and `TsaCanOnlyAccessURLs`, all optional.
//! - `Certificate` names a certificate file (`signtool /f`); `Thumbprint` names
//!   a certificate in the Windows certificate store (`signtool /sha1`). One of
//!   the two is required by `Script::Release::Sign`.
//! - `MUST` pin the serde keys to the shipped spellings `certificate`,
//!   `thumbprint`, `timestamp_server` and `tsa_can_only_access_urls`
//!   (mechanism: `#[serde(rename = "...")]`).
//!
//! ## Limits
//!
//! - Does not carry a password: `Certificate` is a path, not a secret;
//!   `Script::Release::Sign` reads an optional password from
//!   `LAND_WINDOWS_CERTIFICATE_PASSWORD` and masks it in printed output. A
//!   `Thumbprint` selects a certificate already installed in the store, so no
//!   password is passed for that flow.
//! - Does not validate the thumbprint syntax itself: `Script::Release::Sign`
//!   passes it verbatim to `signtool /sha1` and `signtool` refuses an unknown
//!   certificate.
//! - Does not enforce the timestamp authority's host list itself: the field
//!   bounds what may be reached only when a reader applies it, and
//!   `Script::Release::Sign` refuses a `timestamp_server` outside a non-empty
//!   list.
//! - Does not supply a default: an absent field deserialises to `None`.

/// The Windows signing settings.
#[derive(Debug, Deserialize, Clone)]
pub struct SignWindows {
	/// The path of the signing certificate.
	#[serde(rename = "certificate")]
	pub Certificate: Option<String>,

	/// The SHA-1 thumbprint of a certificate in the Windows certificate store.
	#[serde(rename = "thumbprint")]
	pub Thumbprint: Option<String>,

	/// The timestamp server the signature is dated by.
	#[serde(rename = "timestamp_server")]
	pub TimestampServer: Option<String>,

	/// The URLs the timestamp authority may reach.
	#[serde(rename = "tsa_can_only_access_urls")]
	pub TsaCanOnlyAccessURLs: Option<Vec<String>>,
}

// Canonical ConfigurationCoreSignWindows Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	SignWindowsKind,
	"ConfigurationCoreSignWindows",
	SignWindows,
	Columns = [
		"Certificate",
		"Thumbprint",
		"TimestampServer",
		"TsaCanOnlyAccessURLs"
	]
);

/// Canonical Container row for one SignWindows.
pub type SignWindowsContainer = Carrier::Row<SignWindowsKind>;

impl SignWindows {
	/// Wraps this SignWindows row as one canonical Container row.
	pub fn As_Container(&self) -> SignWindowsContainer {
		SignWindowsContainer::From_Body(
			String::from("ConfigurationCoreSignWindows"),
			self.clone(),
		)
	}
}

use serde::Deserialize;
