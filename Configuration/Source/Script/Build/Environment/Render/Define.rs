//! # Script::Build::Environment::Render::Define: The Cocoon `define` blob the resolved environment produces.

/// The Cocoon `define` blob the resolved environment produces.
pub(crate) fn Fn(Environment:&BBTreeMap<String, String>) -> ErrorResultType<String> {

	let mut Out:serde_json::Map<String, serde_json::Value> =
		serde_json::Map::new();

	for (Key, Value) in Environment {
		let Token = M!(Take_Some_Or(
			crate::Script::Build::Environment::Render::Token::Fn(Key),

			Token,

			continue
		));

		Out.insert(
			Token,

			serde_json::Value::String(
				serde_json::to_string(Value)
					.map_err(|Cause| RuntimeErrorEnum::Manifest(Cause.to_string()))?,
			),
		);
	}

	serde_json::to_string(&Out)
		.map_err(|Cause| RuntimeErrorEnum::Manifest(Cause.to_string()))
}

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
