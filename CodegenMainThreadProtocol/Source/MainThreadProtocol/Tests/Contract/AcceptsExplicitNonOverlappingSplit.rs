//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Contract::AcceptsExplicitNonOverlappingSplit: an explicit non-overlapping Split row is accepted

/// An explicit non-overlapping Split row is accepted
#[test]
fn Contract_Accepts_Explicit_Non_Overlapping_Split() {
	let mut Errors = Vec::new();

	Validate_Contract(
		"MainThreadSampleShape/$sample",
		&json!({
			"Event": false,
			"EventForwarding": "None",
			"Guard": null,
			"Method": "$sample",
			"MountainForward": true,
			"MountainReply": "RelayResult",
			"ObjectKey": "sample",
			"Origin": "ExtHost",
			"Owner": "Split",
			"ProviderIDOwner": null,
			"RawRelay": true,
			"Refresh": null,
			"Register": false,
			"RequiresReplyRouting": true,
			"ReturnType": "Promise<number>",
			"ReturnVoid": false,
			"SideEffect": "NonOverlapping",
			"StockReply": "None",
		}),
		&mut Errors,
	);

	assert!(
		Errors.is_empty(),
		"explicit non-overlapping Split must be accepted: {Errors:?}"
	);
}

use serde_json::json;

use crate::MainThreadProtocol::Contract::Validate::Fn as Validate_Contract;
