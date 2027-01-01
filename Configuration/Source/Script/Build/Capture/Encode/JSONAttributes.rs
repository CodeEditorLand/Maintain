//! # Script::Build::Capture::Encode::JSONAttributes: The positional `key=value` pairs as OTLP attribute objects.

/// The positional `key=value` pairs as OTLP attribute objects.
pub(crate) fn Fn(Properties:&[String]) -> ErrorResultType<String> {

	let mut Out:Vec<String> = Vec::new();

	for Each in Properties {
		let (Key, Value) = M!(Take_Some_Or(Each.split_once('='), Pair, {
			return Err(RuntimeErrorEnum::Refused(format!(
				"property `{}` is not key=value",

				Each
			)));
		}));

		Out.push(format!(
			"{{\"key\":{},\"value\":{{\"stringValue\":{}}}}}",

			crate::Script::Build::Capture::Encode::Quote::Fn(Key),

			crate::Script::Build::Capture::Encode::Quote::Fn(Value)
		));
	}

	Ok(Out.join(","))
}

use std::io::Read;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
