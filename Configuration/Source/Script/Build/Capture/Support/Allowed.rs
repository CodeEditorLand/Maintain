//! # Script::Build::Capture::Support::Allowed: Whether the master telemetry switch allows a capture.

/// Whether the master telemetry switch allows a capture.
pub(crate) fn Fn(Environment:&BBTreeMap<String, String>) -> bool {
	match M!(Environment |> Key("Capture") |> Map(|Each| Each.as_str())) {
		Some("false") | Some("0") | Some("off") => false,

		_ => true,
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
