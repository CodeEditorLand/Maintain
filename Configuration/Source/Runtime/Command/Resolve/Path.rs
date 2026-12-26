//! # Runtime::Command::Resolve::Path::Fn: the full path of a bare program on PATH

/// The full path of `Program` when it is a bare name found on `PATH`.
pub fn Fn(Program:&str) -> Option<PathBuf> {

	let Name = Std_Path::new(Program);

	if Program.is_empty()

		|| Name.is_absolute()

		|| Name.components().count() > 1
		|| Program.contains('/')

		|| Program.contains('\\')

	{
		return None;
	}

	let Base = std::env::var_os("PATH")?;

	let Extensions = super::Suffixes::Fn(Program);

	for Directory in std::env::split_paths(&Base) {
		if Directory.as_os_str().is_empty() {
			continue;
		}

		for Suffix in &Extensions {
			// Lower-case the suffix so the resolved path spells `.cmd`/`.bat`
			// the way the std batch-file launcher recognises it, even when
			// `PATHEXT` is upper-case; Windows lookups are case-insensitive.
			let Candidate = Directory
				.join(format!("{Program}{}", Suffix.to_ascii_lowercase()));

			if Candidate.is_file() {
				return Some(Candidate);
			}
		}
	}

	None
}

use std::path::{Path as Std_Path, PathBuf};
