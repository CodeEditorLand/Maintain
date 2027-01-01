//! # Configuration::Workbench::Feature: one workbench's feature set
//!
//! ## Contract
//!
//! - `WorkbenchFeatureRow`: one workbench's feature set: `Description`,
//!   `Coverage`, `Complexity`, `Polyfills`, `MountainProviders`,
//!   `WindServices`, `ElectronAPIs`, `Recommended` and `RecommendedFor`, all
//!   optional.
//! - `Lookup::Fn(Configuration, Name) -> Option<&Struct>`: the feature set
//!   `Configuration.Workbench.Features` declares under `Name`, borrowed.
//! - `MUST NOT` panic on a lookup miss: an absent `Workbench` block, an absent
//!   `Features` map or an unknown `Name` is `None` (mechanism: `Option` and the
//!   `match` arms).
//! - `MUST` pin the serde keys to the shipped spellings `description`,
//!   `coverage`, `complexity`, `polyfills`, `mountain_providers`,
//!   `wind_services`, `electron_apis`, `recommended` and `recommended_for`
//!   (mechanism: `#[serde(rename = "...")]`).
//!
//! ## Limits
//!
//! - Does not treat an absent switch as off: an absent switch is `None`, and
//!   the reader decides.
//!
//! Cohesive mechanism: `Lookup::Fn` borrows the `WorkbenchFeatureRow` it looks
//! up; the record and its lookup stay in the one file.

pub mod Lookup {
	//! # Configuration::Workbench::Feature::Lookup: one workbench's features
	//!
	//! ## Contract
	//!
	//! - `Fn(Configuration, Name) -> Option<&Feature::WorkbenchFeatureRow>`:
	//!   the feature set `Configuration.Workbench.Features` declares under
	//!   `Name`.
	//! - `MUST NOT` panic on a miss: an absent block or an unknown name is
	//!   `None` (mechanism: `Option` and the `match` arms).
	//!
	//! ## Limits
	//!
	//! - Does not invent a workbench: only declared types resolve.
	//! - Does not copy the features; the borrow is tied to `Configuration`.

	/// One workbench's feature set, borrowed from the configuration.
	pub fn Fn<'a>(
		Configuration: &'a crate::Configuration::MaintainConfigurationRow,

		Name: &str,
	) -> Option<&'a crate::Configuration::Workbench::Feature::WorkbenchFeatureRow>
	{
		match &Configuration.Workbench {
			Some(Block) => {
				match &Block.Features {
					Some(Declared) => return Declared.get(Name),

					None => {},
				}
			},

			None => {},
		}

		None
	}
}

/// The feature set of one workbench type.
#[derive(Debug, Deserialize, Clone)]
pub struct WorkbenchFeatureRow {
	/// The prose that describes the workbench.
	#[serde(rename = "description")]
	pub Description: Option<String>,

	/// The share of the API surface the workbench covers.
	#[serde(rename = "coverage")]
	pub Coverage: Option<String>,

	/// The complexity level the workbench is rated at.
	#[serde(rename = "complexity")]
	pub Complexity: Option<String>,

	/// Whether the workbench needs a polyfill layer.
	#[serde(rename = "polyfills")]
	pub Polyfills: Option<bool>,

	/// Whether the workbench uses Mountain providers.
	#[serde(rename = "mountain_providers")]
	pub MountainProviders: Option<bool>,

	/// Whether the workbench uses Wind services.
	#[serde(rename = "wind_services")]
	pub WindServices: Option<bool>,

	/// Whether the workbench uses Electron APIs.
	#[serde(rename = "electron_apis")]
	pub ElectronAPIs: Option<bool>,

	/// Whether the file recommends the workbench.
	#[serde(rename = "recommended")]
	pub Recommended: Option<bool>,

	/// The use cases the file recommends the workbench for.
	#[serde(rename = "recommended_for")]
	pub RecommendedFor: Option<Vec<String>>,
}

use serde::Deserialize;
