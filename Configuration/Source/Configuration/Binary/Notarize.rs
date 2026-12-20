//! # Configuration::Binary::Notarize: how the product is notarized
//!
//! ## Contract
//!
//! - `Struct`: the notarization settings of each platform; currently only the
//!   optional `MacOS` block.
//! - `MUST` pin the serde key `macos` (mechanism: `#[serde(rename)]`).
//!
//! ## Limits
//!
//! - Covers macOS only today.
//! - Does not notarize anything and does not carry a password; it names the
//!   settings only.
//!
//! Because: notarization is a shipping step with its own credentials, and
//! keeping it separate from signing makes a platform that signs without
//! notarizing visible in the file.

use serde::Deserialize;

pub mod MacOS {
	//! # Configuration::Binary::Notarize::MacOS: the macOS notarization
	//! settings
	//!
	//! ## Contract
	//!
	//! - `Struct`: the Apple ID, the environment variable carrying its
	//!   password, and the team identifier, each optional.
	//! - `MUST` pin the serde keys `apple_id`, `password_env` and `team_id`
	//!   (mechanism: `#[serde(rename)]`).
	//! - `MUST NOT` store the password itself (mechanism: the field is the
	//!   variable name).
	//!
	//! ## Limits
	//!
	//! - Does not resolve the environment variable or verify the credentials.
	//! - An absent value is `None`.
	//!
	//! Because: one of the three values is a secret, and naming the variable
	//! keeps the secret out of the configuration file.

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
