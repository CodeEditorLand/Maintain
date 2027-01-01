//! # Configuration::Workbench: the workbench settings
//!
//! ## Contract
//!
//! - `ConfigurationWorkbench`: the workbench settings: `Default`, `Available`
//!   and `Features`, all optional; `Features` maps a workbench type to its
//!   `Feature::WorkbenchFeatureRow`.
//! - `MUST` pin the serde keys to the shipped spellings `default`, `available`
//!   and `features` (mechanism: `#[serde(rename = "...")]`).
//! - Declares the workbench relations `Default` and `Feature`.
//!
//! ## Limits
//!
//! - Does not validate a profile's workbench against `Available`; the build
//!   profile validator reports an undeclared workbench.
//! - Does not supply a default workbench: an absent `Default` is `None`.
//! - Does not resolve a feature set; `Feature::Lookup::Fn` does.

pub mod Default;

pub mod Feature;

/// The workbench settings of the configuration file.
#[derive(Debug, Deserialize, Clone)]
pub struct ConfigurationWorkbench {
	/// The workbench type used when a profile names none.
	#[serde(rename = "default")]
	pub Default: Option<String>,

	/// The workbench types the file declares.
	#[serde(rename = "available")]
	pub Available: Option<Vec<String>>,

	/// The feature set of each workbench type.
	#[serde(rename = "features")]
	pub Features: Option<BBTreeMap<String, Feature::WorkbenchFeatureRow>>,
}

use bbtree::unsync::BBTreeMap;
use serde::Deserialize;
