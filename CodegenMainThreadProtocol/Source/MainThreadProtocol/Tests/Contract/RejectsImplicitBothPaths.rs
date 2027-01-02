//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Contract::RejectsImplicitBothPaths: a contract declaring both raw relay and Mountain forward without an explicit non-overlapping split is refused, and an implicit Split is refused

/// A contract declaring both raw relay and Mountain forward without an explicit
/// non-overlapping split is refused, and an implicit Split is refused
#[test]
fn Contract_Rejects_Implicit_Both_Paths_And_Implicit_Split() {
	let mut Errors = Vec::new();

	Validate_Contract(
		"MainThreadSampleShape/$sample",
		&json!({
			"Event": false,
			"EventForwarding": "None",
			"Guard": {"Condition": "NativeExtensionHostRPC", "YieldTo": "Stock"},
			"Method": "$sample",
			"MountainForward": true,
			"MountainReply": "RelayResult",
			"ObjectKey": "sample",
			"Origin": "ExtHost",
			"Owner": "StockRenderer",
			"ProviderIDOwner": null,
			"RawRelay": true,
			"Refresh": null,
			"Register": false,
			"RequiresReplyRouting": true,
			"ReturnVoid": false,
			"SideEffect": "StockOnly",
			"StockReply": "AwaitRenderer",
		}),
		&mut Errors,
	);

	assert!(Errors.iter().any(|Each| Each.contains(
		"RawRelay and MountainForward are both true without an explicit non-overlapping side-effect contract"
	)));

	assert!(Errors.iter().any(|Each| {
		Each.contains(
			"MountainForward must be true iff Owner is Mountain or Split",
		)
	}));
}

use serde_json::json;

use crate::MainThreadProtocol::Contract::Validate::Fn as Validate_Contract;
