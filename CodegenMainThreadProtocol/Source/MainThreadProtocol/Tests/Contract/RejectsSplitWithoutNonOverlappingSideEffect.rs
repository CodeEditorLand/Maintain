//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Contract::RejectsSplitWithoutNonOverlappingSideEffect: a Split row requires RawRelay, MountainForward and SideEffect NonOverlapping

/// A Split row requires RawRelay, MountainForward and SideEffect NonOverlapping
#[test]
fn Contract_Rejects_Split_Without_Non_Overlapping_Side_Effect() {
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
			"ReturnVoid": false,
			"SideEffect": "StockOnly",
			"StockReply": "None",
		}),
		&mut Errors,
	);

	assert!(Errors.iter().any(|Each| {
		Each.contains(
			"Split requires RawRelay, MountainForward and SideEffect NonOverlapping",
		)
	}));
}

use serde_json::json;

use crate::MainThreadProtocol::Contract::Validate::Fn as Validate_Contract;
