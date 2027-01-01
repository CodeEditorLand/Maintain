//! # Test::Build::Variant::Environment::RouteEnvRefusesUnknownNamingKnown: RouteEnvRefusesUnknownNamingKnown

#[test]
fn RouteEnvRefusesUnknownNamingKnown() {

	match Route_Env("Nope").expect_err("unknown is refused") {
		RuntimeErrorEnum::Refused(Message) => {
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

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use LibraryMaintain::Build::Resolution::Variant::Route::Route_Env::Fn;
