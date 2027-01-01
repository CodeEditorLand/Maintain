//! # Runtime::Shell::Environment::Augment: prefixes, then the shell directory, then the base entries

/// Prefixes, then the shell directory, then the base entries, each once.
pub(super) fn Fn(Base: Vec<PathBuf>, Prefixes: &[PathBuf]) -> Vec<PathBuf> {
	let mut Out: Vec<PathBuf> = Vec::new();

	for Each in Prefixes {
		super::Push::Fn(&mut Out, Each);
	}

	if let Some(Directory) = super::super::Resolve::Directory::Fn() {
		super::Push::Fn(&mut Out, &Directory);
	}

	for Each in Base {
		super::Push::Fn(&mut Out, &Each);
	}

	Out
}

use std::path::PathBuf;
