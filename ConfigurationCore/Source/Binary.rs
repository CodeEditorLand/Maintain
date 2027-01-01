//! # ConfigurationCore::Binary: how the product is named and shipped
//!
//! ## Contract
//!
//! - `ConfigurationCoreBinary`: the product naming and shipping settings:
//!   `NameTemplate`, `IdentifierTemplate`, `VersionFormat`, `Sign`, `Notarize`
//!   and `Updater`.
//! - `MUST` pin every serde key with an explicit `#[serde(rename = "...")]`
//!   (mechanism: per-field attributes).
//! - `Schema index`: declares `Notarize`, `Sign` and `Updater` beside
//!   `ConfigurationCoreBinary`.
//!
//! ## Limits
//!
//! - Does not itself derive the product name or sign, notarize or update
//!   anything; it declares the settings.
//!   `Script::Release::{Sign,Notarize,Updater}` consume the platform blocks to
//!   produce the artefacts, and `Build::Driver::Export` verifies a pre-existing
//!   signature, notarization ticket or updater manifest when a `Sign`,
//!   `Notarize` or `Updater` block is non-empty.
//! - Does not load the configuration; `Configuration::Load` owns the reader.
//!
//! Because: the product name is derived from the profile, and the derivation
//! must be the same for the build, the bundle and the updater.

pub mod Notarize;

pub mod Sign;

pub mod Updater;

/// The naming and shipping settings of the product.
#[derive(Debug, Deserialize, Clone)]
pub struct ConfigurationCoreBinary {
	/// The template the product name is generated from.
	#[serde(rename = "name_template")]
	pub NameTemplate: Option<String>,

	/// The template the bundle identifier is generated from.
	#[serde(rename = "identifier_template")]
	pub IdentifierTemplate: Option<String>,

	/// The template the product version is generated from.
	#[serde(rename = "version_format")]
	pub VersionFormat: Option<String>,

	/// The signing settings.
	#[serde(rename = "sign")]
	pub Sign: Option<Sign::BinarySign>,

	/// The notarization settings.
	#[serde(rename = "notarize")]
	pub Notarize: Option<Notarize::BinaryNotarize>,

	/// The updater settings.
	#[serde(rename = "updater")]
	pub Updater: Option<Updater::BinaryUpdater>,
}

// Canonical ConfigurationCoreConfigurationCoreBinary Container kind (`Body =
// Struct`).
Carrier::Define_Container_Kind!(
	ConfigurationCoreBinaryKind,
	"ConfigurationCoreConfigurationCoreBinary",
	ConfigurationCoreBinary,
	Columns = [
		"NameTemplate",
		"IdentifierTemplate",
		"VersionFormat",
		"Sign",
		"Notarize",
		"Updater"
	]
);

/// Canonical Container row for one ConfigurationCoreBinary.
pub type ConfigurationCoreBinaryContainer =
	Carrier::Row<ConfigurationCoreBinaryKind>;

impl ConfigurationCoreBinary {
	/// Wraps this ConfigurationCoreBinary row as one canonical Container row.
	pub fn As_Container(&self) -> ConfigurationCoreBinaryContainer {
		ConfigurationCoreBinaryContainer::From_Body(
			String::from("ConfigurationCoreConfigurationCoreBinary"),
			self.clone(),
		)
	}
}

use serde::Deserialize;
