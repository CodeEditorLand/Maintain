//! # Script::Build::Capture::Encode::JSONAttributes: The positional `key=value` pairs as OTLP attribute objects.

/// The positional `key=value` pairs as OTLP attribute objects.
pub(crate) fn Fn(Properties:&[String]) -> Type<String> {
	let mut Out:Vec<String> = Vec::new();

	for Each in Properties {
		let (Key, Value) = M!(Take_Some_Or(Each.split_once('='), Pair, {
			return Err(Enum::Refused(format!(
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

use std::{fs, io::Read, path::Path};

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Codegen::Product,
};
use ::Runtime::Command;
