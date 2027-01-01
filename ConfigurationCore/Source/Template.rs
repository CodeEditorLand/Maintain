//! # ConfigurationCore::Template: the values every profile starts from
//!
//! ## Contract
//!
//! - `ConfigurationCoreTemplate`: the template environment `Environment`, deserialised from the
//!   key `env`.
//! - `MUST` pin the serde key to the shipped spelling `env` (mechanism:
//!   `#[serde(rename = "...")]`).
//!
//! ## Limits
//!
//! - Does not carry a profile-specific value; those belong to the profile.
//! - Does not supply a default map: an absent `env` key fails to deserialise.
//! - Does not apply the template; `Configuration::Profile::Environment::Fn`
//!   layers a profile over it.

/// The template values every profile starts from.
#[derive(Debug, Deserialize, Clone)]
pub struct ConfigurationCoreTemplate {

	/// The environment variables every profile inherits.
	#[serde(rename = "env")]
	pub Environment: BBTreeMap<String, String>,
}

// Canonical ConfigurationCoreConfigurationCoreTemplate Container kind (`Body =
// Struct`).
Carrier::Define_Container_Kind!(
	ConfigurationCoreTemplateKind,

	"ConfigurationCoreConfigurationCoreTemplate",

	ConfigurationCoreTemplate,

	Columns = ["Environment"]
);

/// Canonical Container row for one ConfigurationCoreTemplate.
pub type ConfigurationCoreTemplateContainer =
	Carrier::Row<ConfigurationCoreTemplateKind>;

impl ConfigurationCoreTemplate {

	/// Wraps this ConfigurationCoreTemplate row as one canonical Container row.
	pub fn As_Container(&self) -> ConfigurationCoreTemplateContainer {
		ConfigurationCoreTemplateContainer::From_Body(
			String::from("ConfigurationCoreConfigurationCoreTemplate"),

			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;

use serde::Deserialize;
