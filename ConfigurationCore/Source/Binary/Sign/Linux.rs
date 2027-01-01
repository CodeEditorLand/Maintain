//! # ConfigurationCore::Binary::Sign::Linux: the Linux signing settings
//!
//! ## Contract
//!
//! - `SignLinux`: the Linux package-signing settings: `GPGKey` and
//!   `GPGPassphraseEnvironmentVariable`, both optional.
//! - `MUST` pin the serde keys to the shipped spellings `gpg_key` and
//!   `gpg_passphrase_env` (mechanism: `#[serde(rename = "...")]`).
//!
//! ## Limits
//!
//! - Does not carry a passphrase: only the name of the environment variable
//!   that holds it is declared; `Script::Release::Sign` resolves it and refuses
//!   when the variable is unset.
//! - Does not supply a default key: an absent field deserialises to `None`.
//!
//! Because: the passphrase must come from the environment, so naming the
//! variable keeps it out of the configuration file.

/// The Linux signing settings.
#[derive(Debug, Deserialize, Clone)]
pub struct SignLinux {
	/// The GPG key that signs the package.
	#[serde(rename = "gpg_key")]
	pub GPGKey: Option<String>,

	/// The environment variable that carries the key's passphrase.
	#[serde(rename = "gpg_passphrase_env")]
	pub GPGPassphraseEnvironmentVariable: Option<String>,
}

// Canonical ConfigurationCoreSignLinux Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	SignLinuxKind,
	"ConfigurationCoreSignLinux",
	SignLinux,
	Columns = ["GPGKey", "GPGPassphraseEnvironmentVariable"]
);

/// Canonical Container row for one SignLinux.
pub type SignLinuxContainer = Carrier::Row<SignLinuxKind>;

impl SignLinux {
	/// Wraps this SignLinux row as one canonical Container row.
	pub fn As_Container(&self) -> SignLinuxContainer {
		SignLinuxContainer::From_Body(
			String::from("ConfigurationCoreSignLinux"),
			self.clone(),
		)
	}
}

use serde::Deserialize;
