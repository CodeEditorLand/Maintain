//! # Build::Resolution::Route::Table::Overlay: One overlay -> implied preset row (`None` for tier-only overlays).

/// One overlay -> implied preset row (`None` for tier-only overlays).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableOverlayRow {

	pub Name:String,

	pub Preset:Option<String>,
}

use crate::Build::Resolution::Route::{
	Table::{
		Preset::TablePreset as Preset,
	},
};

use self::TableOverlayRow as Overlay;
