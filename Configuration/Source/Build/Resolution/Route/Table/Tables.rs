//! # Build::Resolution::Route::Table::Tables: The parsed Route record tables.

/// The parsed Route record tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableTables {

	pub Presets:Vec<Preset>,

	pub Profiles:Vec<Profile>,

	pub Overlays:Vec<Overlay>,
}

use crate::Build::Resolution::Route::{
	Parse::{
		Tables::Fn as Tables,
	},
	Table::{
		Overlay::TableOverlayRow as Overlay,
		Preset::TablePreset as Preset,
		Profile::TableProfile as Profile,
	},
};

use self::TableTables as Tables;
