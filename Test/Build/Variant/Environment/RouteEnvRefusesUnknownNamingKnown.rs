//! # Test::Build::Variant::Environment::RouteEnvRefusesUnknownNamingKnown: RouteEnvRefusesUnknownNamingKnown

#[test]
fn Fn() {
	match Route_Env("Nope").expect_err("unknown is refused") {
		Enum::Refused(Message) => {
			assert!(
				Message.contains("Unknown Variant 'Nope'"),
				"names the refused value: {Message}"
			);

			assert!(
				Message.contains("routes: R1-R43"),
				"names the route range: {Message}"
			);

			assert!(
				Message.contains("presets: Server"),
				"names the presets: {Message}"
			);
		},

		Other => panic!("expected Refused, got {Other}"),
	}
}

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::Enum;
use LibraryMaintain::{
	Build::Resolution::Variant::{
		Route::{
			Canonical_Route::Fn as Canonical_Route,
			Route_Env::Fn as Route_Env,
			Route_Of::Fn as Route_Of,
			Shells::Fn as Shells,
		},
		Shell::Apply_Shell::Fn as Apply_Shell,
	},
};
