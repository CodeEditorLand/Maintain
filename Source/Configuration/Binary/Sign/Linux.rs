//! # Configuration::Binary::Sign::Linux: the Linux signing settings
//!
//! ## What this is
//!
//! The GPG key that signs a Linux package, and the environment variable that
//! carries its passphrase.
//!
//! ## Why it exists
//!
//! A Linux package is signed by a key, and the key's passphrase must come
//! from the environment rather than the file. Naming both here keeps the
//! passphrase out of the configuration.
//!
//! ## What it refuses
//!
//! - A passphrase: only the variable that carries it is named.
//! - A derived key: every field pins the shipped spelling, including `gpg_key`
//!   and `gpg_passphrase_env`.
//! - A default key: an absent key is `None`.

use serde::Deserialize;

/// The Linux signing settings.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The GPG key that signs the package.
	#[serde(rename = "gpg_key")]
	pub GPGKey:Option<String>,

	/// The environment variable that carries the key's passphrase.
	#[serde(rename = "gpg_passphrase_env")]
	pub GPGPassphraseEnvironmentVariable:Option<String>,
}
