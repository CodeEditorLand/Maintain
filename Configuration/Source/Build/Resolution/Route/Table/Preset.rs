//! # Build::Resolution::Route::Table::Preset: One Mountain route preset row.

/// One Mountain route preset row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TablePreset {
	pub Name: String,

	pub Shell: String,

	pub Workbench: String,

	pub ExtensionHost: String,

	pub Transport: String,

	pub Compile: String,
}

use self::TablePreset as Preset;
