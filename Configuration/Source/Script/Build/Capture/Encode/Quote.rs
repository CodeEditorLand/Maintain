//! # Script::Build::Capture::Encode::Quote: One string as a JSON string literal.

/// One string as a JSON string literal.
pub(crate) fn Fn(Value:&str) -> String {
	M!(Take_Ok_Or(serde_json::to_string(Value), Quoted, _, "\"\"".to_string()))
}

use std::{fs, io::Read, path::Path};

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Codegen::Product,
};
use ::Runtime::Command;
