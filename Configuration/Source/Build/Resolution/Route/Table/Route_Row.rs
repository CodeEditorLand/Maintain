//! # Build::Resolution::Route::Table::Route_Row: One profile mapped onto a Route/Variant row.

/// One profile mapped onto a Route/Variant row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableRoute_Row {

	pub Profile:String,

	pub Preset:String,

	pub LandRoute:String,

	pub Variant:String,

	pub Pack:String,

	pub Boot:bool,

	pub Rest:String,
}

use crate::Build::Resolution::Route::{
	Table::{
		Preset::TablePreset as Preset,
		Profile::TableProfile as Profile,
	},
};

use self::TableRoute_Row as Route_Row;
