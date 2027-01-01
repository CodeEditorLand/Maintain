//! # Runtime::Shell::Environment::Path: the PATH for a child that may run a `.sh` script

/// The `PATH` for a child that may run a `.sh` script.
pub fn Fn(Prefixes: &[PathBuf]) -> String {
	let Base = Hosted::Environment::Read::OS("PATH").unwrap_or_default();

	let Text = Base.to_string_lossy().into_owned();

	let Parts =
		super::Augment::Fn(std::env::split_paths(&Base).collect(), Prefixes);

	super::Join::Fn(&Parts, &Text)
}

use std::path::PathBuf;
