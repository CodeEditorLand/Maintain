//! # ConfigurationCore::Environment::Info: one declared variable
//!
//! ## Contract
//!
//! - `EnvironmentInfo`: one declared environment variable: `VarType`,
//!   `Description`, `Values`, `Default`, `ConfigPath` and `Sensitive`, all
//!   optional.
//! - `MUST` pin the serde keys to the shipped spellings `type`, `description`,
//!   `values`, `default`, `config_path` and `sensitive` (mechanism:
//!   `#[serde(rename = "...")]`).
//!
//! ## Limits
//!
//! - Does not carry a value: `Sensitive` marks a variable, it never holds the
//!   secret.
//! - Does not parse `Default` or validate it against `Values`: both are strings
//!   the reader interprets.
//! - Does not supply a default: an absent field deserialises to `None`.

/// One declared environment variable.
#[derive(Debug, Deserialize, Clone)]
pub struct EnvironmentInfo {
	/// The type the variable is read as.
	#[serde(rename = "type")]
	pub VarType: Option<String>,

	/// The prose that describes the variable.
	#[serde(rename = "description")]
	pub Description: Option<String>,

	/// The values the variable accepts.
	#[serde(rename = "values")]
	pub Values: Option<Vec<String>>,

	/// The value used when the variable is absent.
	#[serde(rename = "default")]
	pub Default: Option<String>,

	/// The configuration path that sets the variable.
	#[serde(rename = "config_path")]
	pub ConfigPath: Option<String>,

	/// Whether the variable carries a secret.
	#[serde(rename = "sensitive")]
	pub Sensitive: Option<bool>,
}

// Canonical ConfigurationCoreEnvironmentInfo Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	EnvironmentInfoKind,
	"ConfigurationCoreEnvironmentInfo",
	EnvironmentInfo,
	Columns = [
		"VarType",
		"Description",
		"Values",
		"Default",
		"ConfigPath",
		"Sensitive"
	]
);

/// Canonical Container row for one EnvironmentInfo.
pub type EnvironmentInfoContainer = Carrier::Row<EnvironmentInfoKind>;

impl EnvironmentInfo {
	/// Wraps this EnvironmentInfo row as one canonical Container row.
	pub fn As_Container(&self) -> EnvironmentInfoContainer {
		EnvironmentInfoContainer::From_Body(
			String::from("ConfigurationCoreEnvironmentInfo"),
			self.clone(),
		)
	}
}

use serde::Deserialize;
