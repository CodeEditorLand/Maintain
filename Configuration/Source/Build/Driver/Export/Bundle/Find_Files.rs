//! # Build::Driver::Export::Bundle::Find_Files: Every regular file with one of `Extensions` at or directly inside `Path`,

/// Every regular file with one of `Extensions` at or directly inside `Path`,
/// sorted.
pub(crate) fn Fn(Path:&std::path::Path, Extensions:&[&str]) -> Vec<PathBuf> {

	let mut Files:Vec<PathBuf> = Vec::new();

	let Matches = |At:&std::path::Path| {
		At.extension().and_then(|Each| Each.to_str()).is_some_and(|Each| {
			Extensions
				.iter()
				.any(|Extension| Extension.eq_ignore_ascii_case(Each))
		})
	};

	if Path.is_file() {
		if Matches(Path) {
			Files.push(Path.to_path_buf());
		}
	} else {
		for At in Hosted::Walk::Entries::Fn(Path) {
			if At.is_file() && Matches(&At) {
				Files.push(At);
			}
		}
	}

	Files.sort();

	Files
}

use std::path::PathBuf;

use crate::Build::Driver::{
	Export::{
		Hook::{
			Build::Fn as Build,
		},
	},
};

use self::Fn as Find_Files;
