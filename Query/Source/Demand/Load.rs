//! # Query::Demand::Load: read a Require document from disk

/// Read a `Require` document from disk.
///
/// # Errors
///
/// Returns an error when the file cannot be read, exceeds 64 KB, is not UTF-8,
/// or is not valid TOML.
pub fn Fn(Path: &Path) -> Result<Request> {
	let Bytes = M!(Take_Ok(std::fs::read(Path), It, Cause, {
		return Err(format!("{}: {}", Path.display(), Cause));
	}));

	match Bytes.len() <= 64 * 1024 {
		true => {},

		false => {
			return Err(format!(
				"{} exceeds the Require budget",
				Path.display()
			));
		},
	}

	let Text = M!(Take_Ok(std::str::from_utf8(&Bytes), It, Cause, {
		return Err(format!("{}: {}", Path.display(), Cause));
	}));

	match toml::from_str(Text) {
		Ok(It) => Ok(It),

		Err(Cause) => Err(format!("{}: {}", Path.display(), Cause)),
	}
}

use std::path::Path;

use super::Contract::{
	Request::ContractRequestRow as Request,
	Result::ContractResultType as Result,
};
