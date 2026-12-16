//! # Configuration::Binary::Notarize::MacOS: the macOS notarization settings
//!
//! ## What this is
//!
//! The Apple ID, the environment variable that carries its password, and the
//! team identifier.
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
