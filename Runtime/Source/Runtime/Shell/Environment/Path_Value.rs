//! # Runtime::Shell::Environment::Path_Value: the PATH over an explicit base value

/// The same over an explicit base `PATH` value.
pub fn Fn(Base: &str, Prefixes: &[PathBuf]) -> String {
	let Parts =
		super::Augment::Fn(std::env::split_paths(Base).collect(), Prefixes);

	super::Join::Fn(&Parts, Base)
}

use std::path::PathBuf;
