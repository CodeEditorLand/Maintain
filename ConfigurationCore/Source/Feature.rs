//! # ConfigurationCore::Feature: one declared feature flag
//!
//! ## Contract
//!
//! - `ConfigurationCoreFeature`: one declared feature flag: `Description`, `Default` and
//!   `DependsOn`, all optional.
//! - `Fn(Flags) -> BBTreeMap<String, String>`: turns each resolved flag into a
//!   `FEATURE_<NAME>` variable, where `NAME` is the flag name upper-cased with
//!   `-` replaced by `_`, and the value is `bool::to_string()`.
//! - `MUST` every entry of `Flags` become one variable (mechanism: `for` over
//!   the map).
//! - `MUST` pin the serde keys to the shipped spellings `description`,
//!   `default` and `depends_on` (mechanism: `#[serde(rename = "...")]`).
//!
//! ## Limits
//!
//! - Does not resolve `Default`: `Configuration::Profile::Feature::Fn` does.
//! - Does not traverse `DependsOn`: this declares the edge, not its order.
//! - Does not validate a flag name or detect two names that collide after the
//!   transform.
//!
//! Test harness: the inline `Tests` module holds the discovery identity
//! `test_features_to_env` and is not renamed.

pub mod Flags;

/// One declared feature flag.
#[derive(Debug, Deserialize, Clone)]
pub struct ConfigurationCoreFeature {

	/// The prose that describes the feature.
	#[serde(rename = "description")]
	pub Description: Option<String>,

	/// The value the feature takes when a profile does not state one.
	#[serde(rename = "default")]
	pub Default: Option<bool>,

	/// The features this one requires.
	#[serde(rename = "depends_on")]
	pub DependsOn: Option<Vec<String>>,
}

// Canonical ConfigurationCoreConfigurationCoreFeature Container kind (`Body =
// Struct`).
Carrier::Define_Container_Kind!(
	ConfigurationCoreFeatureKind,

	"ConfigurationCoreConfigurationCoreFeature",

	ConfigurationCoreFeature,

	Columns = ["Description", "Default", "DependsOn"]
);

/// Canonical Container row for one ConfigurationCoreFeature.
pub type ConfigurationCoreFeatureContainer =
	Carrier::Row<ConfigurationCoreFeatureKind>;

impl ConfigurationCoreFeature {

	/// Wraps this ConfigurationCoreFeature row as one canonical Container row.
	pub fn As_Container(&self) -> ConfigurationCoreFeatureContainer {
		ConfigurationCoreFeatureContainer::From_Body(
			String::from("ConfigurationCoreConfigurationCoreFeature"),

			self.clone(),
		)
	}
}

use serde::Deserialize;
