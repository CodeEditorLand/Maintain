//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Derive::Shape::ContractHelpers: the contract helpers derive the explicit stock ownership contract

/// The contract helpers derive the explicit stock ownership contract
#[test]
fn Contract_Helpers_Derive_Explicit_Stock_Contract() {
	let Fact = SampleFact::Fn();

	assert_eq!(
		Side_Effect_Of("$sample", &Fact, "StockRenderer"),
		"StockOnly"
	);

	assert_eq!(
		Side_Effect_Of("$getTunnels", &Fact, "StockRenderer"),
		"None"
	);

	assert_eq!(
		Object_Key("MainThreadLanguageFeaturesShape"),
		"language.features"
	);

	assert_eq!(Object_Key("MainThreadSCMShape"), "scm");

	assert_eq!(Object_Key("MainThreadChatAgentsShape2"), "chat.agents");

	assert_eq!(Event_Forwarding_Of(false, "StockRenderer", false), "None");

	assert_eq!(
		Event_Forwarding_Of(true, "StockRenderer", false),
		"RawOnly"
	);

	assert_eq!(
		Guard_Of("StockRenderer"),
		json!({"Condition": "NativeExtensionHostRPC", "YieldTo": "Stock"})
	);

	assert_eq!(
		Guard_Of("Mountain"),
		json!({"Condition": "OriginExtHost", "YieldTo": "Mountain"})
	);

	assert!(Guard_Of("Split").is_null());
}

use serde_json::json;

use crate::MainThreadProtocol::{
	Derive::Shape::{EventForwarding::Fn as Event_Forwarding_Of, Guard::Fn as Guard_Of, ObjectKey::Fn as Object_Key, SideEffect::Fn as Side_Effect_Of},
	Tests::Support::SampleFact,
};
