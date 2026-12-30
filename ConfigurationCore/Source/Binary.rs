//! # ConfigurationCore::Binary: how the product is named and shipped
//!
//! ## Contract
//!
//! - `Struct`: the product naming and shipping settings: `NameTemplate`,
//!   `IdentifierTemplate`, `VersionFormat`, `Sign`, `Notarize` and `Updater`.
//! - `MUST` pin every serde key with an explicit `#[serde(rename = "...")]`
//!   (mechanism: per-field attributes).
//! - `Schema index`: declares `Notarize`, `Sign` and `Updater` beside `Struct`.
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

use serde::Deserialize;
