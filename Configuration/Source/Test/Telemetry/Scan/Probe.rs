//! # Test::Telemetry::Scan::Probe: Scan one binary, or report that it was not built.

/// Scan one binary, or report that it was not built.
pub(crate) fn Fn(At:&Path, DryRun:bool) -> Type<Option<Vec<String>>> {
	if !At.is_file() {
		return Ok(None);
	}

	if DryRun {
		println!("  plan\tinspect\t{}", At.display());

		return Ok(Some(Vec::new()));
	}

	let Bytes = fs::read(At).map_err(Enum::IO)?;

	Ok(Some(crate::Test::Telemetry::Match::Hits::Fn(&Bytes)))
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Walk::Entry::Struct as Entry;
