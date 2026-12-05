//! # Configuration::Binary: how the product is named and shipped
//!
//! ## What this is
//!
//! The name, identifier and version templates of the product, plus the three
//! blocks that decide how it is signed, notarized and updated.
//!
//! ## Why it exists
//!
//! The product name is derived from the profile, and the derivation must be
//! the same for the build, the bundle and the updater. Keeping the templates
//! and the three shipping blocks together means one place names the product.
//!
//! ## What it refuses
//!
//! - A hardcoded product name: the templates are the authority.
//! - A derived key: every field pins the shipped spelling.
//! - A signing decision: this declares the settings, it never signs.

use serde::Deserialize;

pub mod Notarize;

pub mod Sign;

pub mod Updater;

/// The naming and shipping settings of the product.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The template the product name is generated from.
	#[serde(rename = "name_template")]
	pub NameTemplate:Option<String>,

	/// The template the bundle identifier is generated from.
	#[serde(rename = "identifier_template")]
	pub IdentifierTemplate:Option<String>,

	/// The template the product version is generated from.
	#[serde(rename = "version_format")]
	pub VersionFormat:Option<String>,

	/// The signing settings.
	#[serde(rename = "sign")]
	pub Sign:Option<Sign::Struct>,

	/// The notarization settings.
	#[serde(rename = "notarize")]
	pub Notarize:Option<Notarize::Struct>,

	/// The updater settings.
	#[serde(rename = "updater")]
	pub Updater:Option<Updater::Struct>,
}
