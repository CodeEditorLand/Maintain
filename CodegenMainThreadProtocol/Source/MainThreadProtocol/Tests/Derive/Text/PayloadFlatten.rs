//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Derive::Text::PayloadFlatten: payload mappings flatten deterministically

/// Payload mappings flatten deterministically
#[test]
fn Payload_Flatten_Is_Deterministic() {
	assert_eq!(Payload_Text(&json!({"Kind": "Positional"})), "Positional");

	assert_eq!(
		Payload_Text(&json!({"Kind": "ChatBuffers", "ArgumentIndex": 2})),
		"ChatBuffers:2"
	);

	assert_eq!(
		Payload_Text(&json!({
			"Kind": "Object",
			"Fields": {"Second": 1, "First": 0}
		})),
		"Object:First=0,Second=1"
	);
}

use serde_json::json;

use crate::MainThreadProtocol::Derive::Text::Payload::Fn as Payload_Text;
