//! # Runtime::Command::Resolve: the executable a bare program name names
//!
//! ## Contract
//!
//! - `Path(Program:&str) -> Option<PathBuf>`: for a bare name (no path
//!   separator), search the live `PATH` in order for the literal name when it
//!   already carries an extension, else for the host's executable suffixes
//!   (`PATHEXT` on Windows, defaulting to `.COM;.EXE;.BAT;.CMD`; the literal
//!   name elsewhere); the first file found wins.
//! - `Fn(Program:&str) -> String`: the path `Path` found, else `Program`
//!   unchanged, so a caller can hand the answer straight to
//!   `std::process::Command::new`.
//! - `MUST` leave a name carrying a path separator (relative or absolute path)
//!   unchanged (mechanism: `Path` returns `None` for such a name).
//! - `MUST` check the live `PATH` on every call, not a cached list (mechanism:
//!   `std::env::var_os` is read per call).
//!
//! ## Limits
//!
//! - Does not execute the program or check the executable bit on Unix.
//! - Does not consult the current directory unless it is on `PATH`.
//! - Does not expand environment variables in `Program`.
//!
//! Because: Windows `CreateProcess` appends only `.exe`, so a bare `pnpm` or
//! `sh` resolves to nothing when the tool is installed as `pnpm.cmd` or
//! `sh.exe`; one resolver makes the process seam find the same executable a
//! user's shell would.

use std::path::{Path as Std_Path, PathBuf};

/// The full path of `Program` when it is a bare name found on `PATH`.
pub fn Path(Program:&str) -> Option<PathBuf> {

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

	let Extensions = Suffixes(Program);

	for Directory in std::env::split_paths(&Base) {
		if Directory.as_os_str().is_empty() {
			continue;
		}

		for Suffix in &Extensions {
			// Lower-case the suffix so the resolved path spells `.cmd`/`.bat`
			// the way the std batch-file launcher recognises it, even when
			// `PATHEXT` is upper-case; Windows lookups are case-insensitive.
			let Candidate =
				Directory.join(format!("{Program}{}", Suffix.to_ascii_lowercase()));

			if Candidate.is_file() {
				return Some(Candidate);
			}
		}
	}

	None
}

/// The resolved spelling a child should run, or `Program` unchanged.
pub fn Fn(Program:&str) -> String {

	match Path(Program) {
		Some(Path) => Path.to_string_lossy().into_owned(),

		None => Program.to_string(),
	}
}

/// The suffixes tried after a bare name, in lookup order.
fn Suffixes(Program:&str) -> Vec<String> {

	if Std_Path::new(Program).extension().is_some() {
		return vec![String::new()];
	}

	#[cfg(windows)]
	{
		let Raw = std::env::var("PATHEXT")
			.unwrap_or_else(|_| String::from(".COM;.EXE;.BAT;.CMD"));

		let mut Out:Vec<String> = Raw
			.split(';')
			.map(|Each| Each.trim())
			.filter(|Each| !Each.is_empty())
			.map(|Each| {
				match Each.starts_with('.') {
					true => Each.to_string(),

					false => format!(".{Each}"),
				}
			})
			.collect();

		if Out.is_empty() {
			Out = [".COM", ".EXE", ".BAT", ".CMD"]
				.iter()
				.map(|Each| (*Each).to_string())
				.collect();
		}

		Out
	}

	#[cfg(not(windows))]
	{
		vec![String::new()]
	}
}
