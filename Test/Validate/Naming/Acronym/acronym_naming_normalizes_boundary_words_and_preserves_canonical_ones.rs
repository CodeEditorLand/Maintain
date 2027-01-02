//! # Test::Validate::Naming::Acronym::acronym_naming_normalizes_boundary_words_and_preserves_canonical_ones: Acronym naming normalizes boundary words and preserves canonical ones.

/// Acronym naming normalizes boundary words and preserves canonical ones.
#[test]
fn acronym_naming_normalizes_boundary_words_and_preserves_canonical_ones() {

	use Check::Acronym_Naming::{Find_Improper, Normalize};

	assert_eq!(Find_Improper("ParseJson"), Some(("Json", "JSON")));

	assert_eq!(Normalize("ParseJson"), "ParseJSON");

	assert_eq!(Find_Improper("GRPCEndpoint"), Some(("GRPC", "gRPC")));

	assert_eq!(Normalize("GRPCEndpoint"), "gRPCEndpoint");

	assert_eq!(Find_Improper("UserId"), Some(("Id", "ID")));

	assert_eq!(Normalize("UserId"), "UserID");

	assert_eq!(Normalize("UserIds"), "UserIDs");

	assert_eq!(Find_Improper("ReactorScmReplay"), Some(("Scm", "SCM")));

	assert_eq!(Normalize("ReactorScmReplay"), "ReactorSCMReplay");

	assert_eq!(Normalize("TauriProfileAcl"), "TauriProfileACL");

	assert_eq!(Normalize("JsoncValue"), "JSONCValue");

	assert_eq!(Normalize("GraphQlQuery"), "GraphQLQuery");

	assert_eq!(Normalize("GraphQLQuery"), "GraphQLQuery");

	for Canonical in [
		"Identity",

		"JSONResponse",

		"UserID",

		"IDs",

		"URLs",

		"DTOs",

		"Rest",

		"Tauri",

		"Vine",

		"Sky",

		"Wind",

		"OTelExporter",

		"gRPCChannel",

		"VSCodeAPI",

		"WebSocketClient",

		"OAuthToken",
	] {
		assert_eq!(Find_Improper(Canonical), None, "{Canonical}");

		assert_eq!(Normalize(Canonical), Canonical, "{Canonical}");
	}
}

use LibraryMaintain::Validate::Check;
