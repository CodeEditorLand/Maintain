//! # Script::Build::Capture::Support::TraceID: A per-run trace id: sixteen random bytes as thirty-two hex digits.

/// A per-run trace id: sixteen random bytes as thirty-two hex digits.
pub(crate) fn Fn() -> String {
	let mut Bytes = [0u8; 16];

	match fs::File::open("/dev/urandom") {
		Ok(mut File) => {
			if File.read_exact(&mut Bytes).is_ok() {
				return crate::Script::Build::Capture::Support::Hex::Fn(&Bytes);
			}
		},

		Err(_) => {},
	}

	let Seed = format!(
		"{}{}",
		std::process::id(),
		Hosted::Time::Now_Nanos::Fn()
	);

	crate::Script::Build::Capture::Support::Hex::Fn(Seed.as_bytes())
}

use std::{fs, io::Read, path::Path};

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Codegen::Product,
};
use ::Runtime::Command;
