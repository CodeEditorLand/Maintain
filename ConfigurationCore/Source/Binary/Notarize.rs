//! # ConfigurationCore::Binary::Notarize: how the product is notarized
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
//! - Does not notarize anything and does not carry a password or API key; it
//!   names the settings only. `Script::Release::Notarize` consumes the macOS
//!   block on macOS (`notarytool submit` and `stapler staple`), and
//!   `Build::Driver::Export` verifies a pre-existing ticket when any Apple-ID
//!   or API-key field is non-empty.
//!
//! Because: notarization is a shipping step with its own credentials, and
//! keeping it separate from signing makes a platform that signs without
//! notarizing visible in the file.

pub mod MacOS {
	//! # ConfigurationCore::Binary::Notarize::MacOS: the macOS notarization
	//! settings
	//!
	//! ## Contract
	//!
	//! - `Struct`: the Apple ID, the environment variable carrying its
	//!   password, and the team identifier for Apple-ID authentication, plus
	//!   the App Store Connect API key path, key id and issuer for API-key
	//!   authentication, each optional.
	//! - `MUST` pin the serde keys `apple_id`, `password_env`, `team_id`,
	//!   `key_path`, `key_id` and `issuer` (mechanism: `#[serde(rename)]`).
	//! - `MUST NOT` store the password or the API key contents (mechanism: the
	//!   password field is the variable name and `key_path` is a path to the
	//!   `.p8` file, read by `notarytool` at run time).
	//!
	//! ## Limits
	//!
	//! - Does not resolve the environment variable or verify the credentials;
	//!   `Script::Release::Notarize` resolves `password_env` and refuses when
	//!   it is unset or empty.
	//! - Does not read or validate the API key file itself;
	//!   `Script::Release::Notarize` requires `key_path`, `key_id` and `issuer`
	//!   together and refuses when the key file is absent.
	//! - Does not mix the two authentication flows: when any API-key field is
	//!   set, all three are required and the Apple-ID fields are ignored;
	//!   otherwise the Apple-ID fields are required.
	//! - An absent value is `None`.
	//!
	//! Because: the Apple-ID password is a secret named through an environment
	//! variable and the API key is a file path, so no credential value is
	//! stored in the configuration file.

	/// The macOS notarization settings.
	#[derive(Debug, Deserialize, Clone)]
	pub struct NotarizeMacOS {
		/// The Apple ID the notarization runs as.
		#[serde(rename = "apple_id")]
		pub AppleID: Option<String>,

		/// The environment variable that carries the Apple ID password.
		#[serde(rename = "password_env")]
		pub PasswordEnvironmentVariable: Option<String>,

		/// The team identifier the product belongs to.
		#[serde(rename = "team_id")]
		pub TeamID: Option<String>,

		/// The path of the App Store Connect API key (`.p8`) file.
		#[serde(rename = "key_path")]
		pub KeyPath: Option<String>,

		/// The App Store Connect API key identifier.
		#[serde(rename = "key_id")]
		pub KeyID: Option<String>,

		/// The App Store Connect API key issuer identifier.
		#[serde(rename = "issuer")]
		pub Issuer: Option<String>,
	}

	use serde::Deserialize;
}

/// The notarization settings of each platform.
#[derive(Debug, Deserialize, Clone)]
pub struct BinaryNotarize {
	/// The macOS notarization settings.
	#[serde(rename = "macos")]
	pub MacOS: Option<MacOS::NotarizeMacOS>,
}

// Canonical ConfigurationCoreNotarizeMacOS Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	NotarizeMacOSKind,
	"ConfigurationCoreNotarizeMacOS",
	BinaryNotarize,
	Columns = ["MacOS"]
);

/// Canonical Container row for one NotarizeMacOS.
pub type NotarizeMacOSContainer = Carrier::Row<NotarizeMacOSKind>;

impl BinaryNotarize {
	/// Wraps this NotarizeMacOS row as one canonical Container row.
	pub fn As_Container(&self) -> NotarizeMacOSContainer {
		NotarizeMacOSContainer::From_Body(
			String::from("ConfigurationCoreNotarizeMacOS"),
			self.clone(),
		)
	}
}

use serde::Deserialize;
