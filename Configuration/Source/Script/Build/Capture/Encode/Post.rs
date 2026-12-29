//! # Script::Build::Capture::Encode::Post: Post one payload with `curl`, through the one command seam.

/// Post one payload with `curl`, through the one command seam.
pub(crate) fn Fn(LandRoot:&Path, URL:&str, Payload:&str) -> Type<()> {
	let Done = Command::Run::Fn(
		"curl",
		&[
			"--silent",
			"--show-error",
			"--max-time",
			"3",
			"-H",
			"Content-Type: application/json",
			"-d",
			Payload,
			URL,
		],
		LandRoot,
	)?;

	match Done.Code {
		0 => Ok(()),

		_ => Err(Enum::Command(format!("curl: {}", Done.Stderr.trim()))),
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
