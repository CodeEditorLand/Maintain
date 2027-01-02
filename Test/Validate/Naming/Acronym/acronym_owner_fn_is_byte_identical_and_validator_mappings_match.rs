//! # Test::Validate::Naming::Acronym::acronym_owner_fn_is_byte_identical_and_validator_mappings_match: Acronym owner Fn is byte identical and validator mappings match.

/// Acronym owner Fn is byte identical and validator mappings match.
#[test]
fn acronym_owner_fn_is_byte_identical_and_validator_mappings_match() {

	use Check::Acronym_Naming;

	use Store::Build::Emit::Command_Registry::Acronym;

	// `Acronym::Fn` stays the generated-identifier contract: registry mappings
	// only.
	for (Input, Expected) in [
		("JsonReader", "JSONReader"),

		("GrpcChannel", "gRPCChannel"),

		("UserId", "UserID"),

		("UserIdList", "UserIDList"),

		("HttpsUrl", "HTTPSURL"),

		("MacOs", "MacOS"),

		("Os", "OS"),

		("MacOS", "MacOS"),

		("Identity", "Identity"),

		("ReactorScmReplay", "ReactorScmReplay"),
	] {
		assert_eq!(Acronym::Fn(Input), Expected, "Fn({Input})");
	}

	// The validator reuses the one canonical table and boundary owner.
	assert_eq!(
		Acronym_Naming::Registry_Mappings.len(),

		Acronym::Registry_Mappings.len()
	);

	assert_eq!(
		Acronym_Naming::Internal_Mappings.len(),

		Acronym::Internal_Mappings.len()
	);

	assert_eq!(
		Acronym_Naming::All_Caps_Improper.len(),

		Acronym::All_Caps_Improper.len()
	);

	for Identifier in [
		"ParseJson",

		"GRPCEndpoint",

		"UserId",

		"UserIds",

		"ReactorScmReplay",

		"TauriProfileAcl",

		"JsoncValue",

		"GraphQlQuery",

		"Identity",

		"UserID",

		"OTelExporter",
	] {
		assert_eq!(
			Acronym_Naming::Find_Improper(Identifier),

			Acronym::Find_Improper(Identifier)
		);

		assert_eq!(
			Acronym_Naming::Normalize(Identifier),

			Acronym::Normalize(Identifier)
		);
	}

	assert_eq!(Acronym::Normalize("ReactorScmReplay"), "ReactorSCMReplay");

	assert_eq!(Acronym::Normalize("ParseJson"), "ParseJSON");

	assert_eq!(Acronym::Normalize("UserId"), "UserID");

	assert_eq!(Acronym::Normalize("OTELExporter"), "OTelExporter");
}

use LibraryMaintain::Validate::Check;
