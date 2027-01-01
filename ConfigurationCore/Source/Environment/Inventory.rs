//! # ConfigurationCore::Environment::Inventory: the variables by layer
//!
//! ## Contract
//!
//! - `EnvironmentInventory`: one optional `BBTreeMap<String,
//!   super::Info::EnvironmentInfo>` per layer: `BuildFlags`, `BuildConfig`,
//!   `Node`, `Rust`, `Mountain`, `Tauri`, `Apple`, `Android`, `CI`, `API` and
//!   `Other`.
//! - `MUST` pin the serde keys to the shipped spellings `build_flags`,
//!   `build_config`, `node`, `rust`, `mountain`, `tauri`, `apple`, `android`,
//!   `ci`, `api` and `other` (mechanism: `#[serde(rename = "...")]`).
//!
//! ## Limits
//!
//! - Does not merge the layers or check that a variable appears in only one of
//!   them.
//! - Does not supply a default: an absent layer deserialises to `None`.
//! - Does not read a variable or supply its runtime value;
//!   `super::Info::EnvironmentInfo` describes each declared variable.

/// The environment variables the build knows, by layer.
#[derive(Debug, Deserialize, Clone)]
pub struct EnvironmentInventory {
	/// The build flag variables.
	#[serde(rename = "build_flags")]
	pub BuildFlags: Option<BBTreeMap<String, super::Info::EnvironmentInfo>>,

	/// The build configuration variables.
	#[serde(rename = "build_config")]
	pub BuildConfig: Option<BBTreeMap<String, super::Info::EnvironmentInfo>>,

	/// The Node.js variables.
	#[serde(rename = "node")]
	pub Node: Option<BBTreeMap<String, super::Info::EnvironmentInfo>>,

	/// The Rust variables.
	#[serde(rename = "rust")]
	pub Rust: Option<BBTreeMap<String, super::Info::EnvironmentInfo>>,

	/// The Mountain variables.
	#[serde(rename = "mountain")]
	pub Mountain: Option<BBTreeMap<String, super::Info::EnvironmentInfo>>,

	/// The Tauri variables.
	#[serde(rename = "tauri")]
	pub Tauri: Option<BBTreeMap<String, super::Info::EnvironmentInfo>>,

	/// The Apple signing variables.
	#[serde(rename = "apple")]
	pub Apple: Option<BBTreeMap<String, super::Info::EnvironmentInfo>>,

	/// The Android variables.
	#[serde(rename = "android")]
	pub Android: Option<BBTreeMap<String, super::Info::EnvironmentInfo>>,

	/// The CI variables.
	#[serde(rename = "ci")]
	pub CI: Option<BBTreeMap<String, super::Info::EnvironmentInfo>>,

	/// The API variables.
	#[serde(rename = "api")]
	pub API: Option<BBTreeMap<String, super::Info::EnvironmentInfo>>,

	/// The variables that belong to no other layer.
	#[serde(rename = "other")]
	pub Other: Option<BBTreeMap<String, super::Info::EnvironmentInfo>>,
}

// Canonical ConfigurationCoreEnvironmentInventory Container kind (`Body =
// Struct`).
Carrier::Define_Container_Kind!(
	EnvironmentInventoryKind,
	"ConfigurationCoreEnvironmentInventory",
	EnvironmentInventory,
	Columns = [
		"BuildFlags",
		"BuildConfig",
		"Node",
		"Rust",
		"Mountain",
		"Tauri",
		"Apple",
		"Android",
		"CI",
		"API",
		"Other"
	]
);

/// Canonical Container row for one EnvironmentInventory.
pub type EnvironmentInventoryContainer = Carrier::Row<EnvironmentInventoryKind>;

impl EnvironmentInventory {
	/// Wraps this EnvironmentInventory row as one canonical Container row.
	pub fn As_Container(&self) -> EnvironmentInventoryContainer {
		EnvironmentInventoryContainer::From_Body(
			String::from("ConfigurationCoreEnvironmentInventory"),
			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;
use serde::Deserialize;
