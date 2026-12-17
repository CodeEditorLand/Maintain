//! # Configuration::Workbench::Feature: one workbench's feature set
//!
//! ## What this is
//!
//! The description, coverage and complexity of a workbench, and the four
//! switches a build reads: polyfills, Mountain providers, Wind services and
//! Electron APIs, plus the recommendation the listing prints.
//!
//! ## Why it exists
//!
//! A workbench is more than a name: the build needs to know which providers
//! it wires and which compatibility layer it carries. Keeping that in one
//! typed block means a build asks the file instead of branching on a string.
//!
//! ## What it refuses
//!
//! - A free-form flag bag: every switch has a name and a type.
//! - A derived key: every field pins the shipped spelling, including
//!   `mountain_providers` and `wind_services`.
//! - A default: an absent switch is `None`, which a reader treats as off.

use serde::Deserialize;

pub mod Lookup {

	//! # Configuration::Workbench::Feature::Lookup: one workbench's features
	//!
	//! ## What this is
	//!
	//! Looks a workbench's feature set up by its type name.
	//!
	//! ## Why it exists
	//!
	//! The profile printer and the validator both ask this question, so a miss
	//! is answered once, as `None`, instead of being indexed twice.
	//!
	//! ## What it refuses
	//!
	//! - A panic on a miss: the answer is `None`.
	//! - An invented workbench: only declared types resolve.
	//! - A copy: the features borrow from the configuration.

	/// One workbench's feature set, borrowed from the configuration.
	pub fn Fn<'a>(
		Configuration:&'a crate::Configuration::Struct,

		Name:&str,
	) -> Option<&'a crate::Configuration::Workbench::Feature::Struct> {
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
pub struct Struct {
	/// The prose that describes the workbench.
	#[serde(rename = "description")]
	pub Description:Option<String>,

	/// The share of the API surface the workbench covers.
	#[serde(rename = "coverage")]
	pub Coverage:Option<String>,

	/// The complexity level the workbench is rated at.
	#[serde(rename = "complexity")]
	pub Complexity:Option<String>,

	/// Whether the workbench needs a polyfill layer.
	#[serde(rename = "polyfills")]
	pub Polyfills:Option<bool>,

	/// Whether the workbench uses Mountain providers.
	#[serde(rename = "mountain_providers")]
	pub MountainProviders:Option<bool>,

	/// Whether the workbench uses Wind services.
	#[serde(rename = "wind_services")]
	pub WindServices:Option<bool>,

	/// Whether the workbench uses Electron APIs.
	#[serde(rename = "electron_apis")]
	pub ElectronApis:Option<bool>,

	/// Whether the file recommends the workbench.
	#[serde(rename = "recommended")]
	pub Recommended:Option<bool>,

	/// The use cases the file recommends the workbench for.
	#[serde(rename = "recommended_for")]
	pub RecommendedFor:Option<Vec<String>>,
}
