//! # ValidateModel::Parse::JSON::Is_Js_Literal: leaf

/// Whether a knowledge-DCE define value is a JSON or JavaScript literal.
pub fn Fn(Value: &serde_json::Value) -> bool {
	let serde_json::Value::String(Text) = Value else {
		return false;
	};

	if serde_json::from_str::<serde_json::Value>(Text).is_ok() {
		return true;
	}

	matches!(Text.as_str(), "true" | "false" | "null" | "undefined")
		|| Is_Number_Literal(Text)
}

use crate::Parse::JSON::Is_Number_Literal::Fn as Is_Number_Literal;
