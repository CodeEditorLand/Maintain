//! # ConfigurationCore::Binary::Sign::MacOS: the macOS signing settings
//!
//! ## Contract
//!
//! - `SignMacOSRow`: the macOS signing settings: `Identity`, `Entitlements`,
//!   `HardenedRuntime` and `GatekeeperAssess`, all optional.
//! - `MUST` pin the serde keys to the shipped spellings `identity`,
//!   `entitlements`, `hardened_runtime` and `gatekeeper_assess` (mechanism:
//!   `#[serde(rename = "...")]`); the camel spelling `hardenedRuntime` is
//!   accepted as an alias because the Tauri configuration uses it.
//!
//! ## Limits
//!
//! - Does not carry a secret: the identity is a name and the signing material
//!   stays in the keychain; `Script::Release::Sign` consumes the block on
//!   macOS.
//! - Does not supply a default: an absent switch deserialises to `None`.

/// The macOS signing settings.
#[derive(Debug, Deserialize, Clone)]
pub struct SignMacOSRow {
	/// The signing identity the build uses.
	#[serde(rename = "identity")]
	pub Identity: Option<String>,

	/// The entitlements file the build applies.
	#[serde(rename = "entitlements")]
	pub Entitlements: Option<String>,

	/// Whether the build enables the hardened runtime.
	#[serde(rename = "hardened_runtime", alias = "hardenedRuntime")]
	pub HardenedRuntime: Option<bool>,

	/// Whether the build asks Gatekeeper to assess the product.
	#[serde(rename = "gatekeeper_assess")]
	pub GatekeeperAssess: Option<bool>,
}

// Canonical ConfigurationCoreSignMacOSRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	SignMacOSRowKind,
	"ConfigurationCoreSignMacOSRow",
	SignMacOSRow,
	Columns =
		["Identity", "Entitlements", "HardenedRuntime", "GatekeeperAssess"]
);

/// Canonical Container row for one SignMacOSRow.
pub type SignMacOSRowContainer = Carrier::Row<SignMacOSRowKind>;

impl SignMacOSRow {
	/// Wraps this SignMacOSRow row as one canonical Container row.
	pub fn As_Container(&self) -> SignMacOSRowContainer {
		SignMacOSRowContainer::From_Body(
			String::from("ConfigurationCoreSignMacOSRow"),
			self.clone(),
		)
	}
}

use serde::Deserialize;
