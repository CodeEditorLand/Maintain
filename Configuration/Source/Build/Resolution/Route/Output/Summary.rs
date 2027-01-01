//! # Build::Resolution::Route::Output::Summary: One-line summary of a Route/Variant row for build output.

/// One-line summary of a Route/Variant row for build output.
pub fn Fn(Row:&Route_Row) -> String {

	format!(
		"route {} preset={} LandRoute={} Variant={} Pack={} Boot={} Rest={}",

		Row.Profile,

		Row.Preset,

		Row.LandRoute,

		Row.Variant,

		match Row.Pack.is_empty() {
			true => "(empty)",

			false => Row.Pack.as_str(),
		},

		Row.Boot,

		Row.Rest
	)
}

use crate::Build::Resolution::Route::{
	Table::{
		Preset::TablePreset as Preset,
		Profile::TableProfile as Profile,
		Route_Row::TableRoute_Row as Route_Row,
	},
};

use self::Fn as Summary;
