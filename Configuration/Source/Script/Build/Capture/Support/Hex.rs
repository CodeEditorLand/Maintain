//! # Script::Build::Capture::Support::Hex: One byte slice as lowercase hex, cut to thirty-two digits.

/// One byte slice as lowercase hex, cut to thirty-two digits.
pub(crate) fn Fn(Bytes:&[u8]) -> String {
	let Out = Hosted::Hex::Fn(Bytes);

	match Out.len() >= 32 {
		true => Out[..32].to_string(),

		false => Out,
	}
}

use std::{fs, io::Read, path::Path};

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Codegen::Product,
};
use ::Runtime::Command;
