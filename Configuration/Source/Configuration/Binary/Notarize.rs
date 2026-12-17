//! # Configuration::Binary::Notarize: how the product is notarized
//!
//! ## What this is
//!
//! One block per platform that notarizes a product. macOS is the only one
//! today.
//!
//! ## Why it exists
//!
//! Notarization is a shipping step with its own credentials, and keeping it
//! separate from signing means a platform can sign without notarizing and
//! the difference is visible in the file.
//!
//! ## What it refuses
//!
//! - A merged signing block: the two steps use different material.
//! - A secret: the block names where the credentials come from.
//! - A derived key: the platform key is pinned.

use serde::Deserialize;

pub mod MacOS {

	//! # Configuration::Binary::Notarize::MacOS: the macOS notarization settings
	//!
	//! ## What this is
	//!
	//! The Apple ID, the environment variable that carries its password, and
	//! the team identifier.
	//!
	//! ## Why it exists
	//!
	//! Notarization needs three values together, and one of them is a secret.
	//! Naming the two identifiers and the variable that carries the password
	//! keeps the secret out of the configuration file.
	//!
	//! ## What it refuses
	//!
	//! - A password: only the variable that carries it is named.
	//! - A derived key: every field pins the shipped spelling, including
	//!   `apple_id`, `password_env` and `team_id`.
	//! - A default: an absent value is `None`.

	use serde::Deserialize;

	/// The macOS notarization settings.
	#[derive(Debug, Deserialize, Clone)]
	pub struct Struct {
		/// The Apple ID the notarization runs as.
		#[serde(rename = "apple_id")]
		pub AppleID:Option<String>,

		/// The environment variable that carries the Apple ID password.
		#[serde(rename = "password_env")]
		pub PasswordEnvironmentVariable:Option<String>,

		/// The team identifier the product belongs to.
		#[serde(rename = "team_id")]
		pub TeamID:Option<String>,
	}
}

/// The notarization settings of each platform.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The macOS notarization settings.
	#[serde(rename = "macos")]
	pub MacOS:Option<MacOS::Struct>,
}
