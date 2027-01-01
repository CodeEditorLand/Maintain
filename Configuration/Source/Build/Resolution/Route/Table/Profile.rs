//! # Build::Resolution::Route::Table::Profile: One profile -> preset row.

/// One profile -> preset row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableProfile {

	pub Name:String,

	pub Preset:String,
}

use crate::Build::Resolution::Route::{
	Table::{
		Preset::TablePreset as Preset,
	},
};

use self::TableProfile as Profile;
