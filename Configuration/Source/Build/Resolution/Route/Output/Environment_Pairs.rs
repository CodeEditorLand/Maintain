//! # Build::Resolution::Route::Output::Environment_Pairs: The environment pairs a Route/Variant row contributes to the build.

/// The environment pairs a Route/Variant row contributes to the build.
///
/// `LandPreset` names the preset in Mountain's own vocabulary (`Server`,
/// `Sidecar`, ...) while `LandRoute` carries the Wind route id (`R2`, `R3`);
/// Mountain's build bakes the preset into its default route so the packaged
/// app opens the route it was built for.
pub fn Fn(Row:&Route_Row) -> Vec<(&'static str, String)> {

	vec![
		(Common::Domain::Route::Environment::Route, Row.LandRoute.clone()),

		("LandPreset", Row.Preset.clone()),

		("Variant", Row.Variant.clone()),

		("Pack", Row.Pack.clone()),

		(
			"Boot",

			match Row.Boot {
				true => "true".to_string(),

				false => "false".to_string(),
			},
		),

		("Product", Row.Rest.clone()),
	]
}

use crate::Build::Resolution::Route::{
	Table::{
		Preset::TablePreset as Preset,
		Route_Row::TableRoute_Row as Route_Row,
	},
};

use self::Fn as Environment_Pairs;
