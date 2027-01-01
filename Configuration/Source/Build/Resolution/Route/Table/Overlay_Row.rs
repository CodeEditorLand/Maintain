//! # Build::Resolution::Route::Table::Overlay_Row: One overlay mapped onto a Route/Variant row (or tier-only).

/// One overlay mapped onto a Route/Variant row (or tier-only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableOverlay_Row {

	pub Overlay:String,

	pub Preset:Option<String>,

	pub Row:Option<Route_Row>,
}

use crate::Build::Resolution::Route::{
	Table::{
		Overlay::TableOverlayRow as Overlay,
		Preset::TablePreset as Preset,
		Route_Row::TableRoute_Row as Route_Row,
	},
};

use self::TableOverlay_Row as Overlay_Row;
