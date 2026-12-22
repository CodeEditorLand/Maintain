//! # Runtime::Shell: the POSIX shell and the PATH a child script needs
//!
//! ## Contract
//!
//! - `Program() -> String`: the POSIX shell a `.sh` child runs under. On Unix
//!   it is `sh`; on Windows it is `sh.exe` found on `PATH` or under the
//!   standard Git for Windows locations (`%ProgramFiles%\Git\usr\bin`,
//!   `%ProgramFiles%\Git\bin`, the x86 and per-user equivalents, and the
//!   install root's `usr/bin`/`bin` for any `git.exe` on `PATH`, including
//!   portable Git layouts), falling back to `sh`.
//! - `Directory() -> Option<PathBuf>`: the directory of an absolute resolved
//!   shell, so a child can find `sh` by name; `None` when the shell is the
//!   bare `sh` name.
//! - `Path(Prefixes:&[PathBuf]) -> String`: the `PATH` value for a child:
//!   `Prefixes` first, then the resolved shell's directory when absent, then
//!   the inherited `PATH`, joined with `std::env::join_paths` (never a literal
//!   separator).
//! - `Path_Value(Base:&str, Prefixes:&[PathBuf]) -> String`: the same over an
//!   explicit base `PATH` value.
//! - `Present() -> bool`: whether the child needs an explicit `PATH` (a shell
//!   directory was found, or an inherited `PATH` exists on Windows).
//! - `MUST NOT` use a literal `:` or `;` to join or split `PATH` (mechanism:
//!   `std::env::join_paths` and `std::env::split_paths`).
//!
//! ## Limits
//!
//! - Does not install Git or a shell; it only probes the filesystem.
//! - Does not validate that a found file is executable; `is_file` is the test.
//! - A `PATH` value `join_paths` cannot represent falls back to the base value
//!   unchanged.

use std::path::{Path as Std_Path, PathBuf};

/// The POSIX shell a `.sh` child runs under.
pub fn Program() -> String {

	match Found() {
		Some(Path) => Path.to_string_lossy().into_owned(),

		None => String::from("sh"),
	}
}

/// The directory of the resolved shell when it is an absolute path.
pub fn Directory() -> Option<PathBuf> {

	Found().and_then(|Path| Path.parent().map(Std_Path::to_path_buf))
}

/// Whether a child needs an explicit `PATH`.
pub fn Present() -> bool {

	Directory().is_some()

		|| (cfg!(windows) && std::env::var_os("PATH").is_some())
}

/// The `PATH` for a child that may run a `.sh` script.
pub fn Path(Prefixes:&[PathBuf]) -> String {

	let Base = std::env::var_os("PATH").unwrap_or_default();

	let Text = Base.to_string_lossy().into_owned();

	let Parts = Augment(std::env::split_paths(&Base).collect(), Prefixes);

	Join(&Parts, &Text)
}

/// The same over an explicit base `PATH` value.
pub fn Path_Value(Base:&str, Prefixes:&[PathBuf]) -> String {

	let Parts = Augment(std::env::split_paths(Base).collect(), Prefixes);

	Join(&Parts, Base)
}

/// Join the parts with the host separator, or fall back unchanged.
fn Join(Parts:&[PathBuf], Fallback:&str) -> String {

	match std::env::join_paths(Parts) {
		Ok(Value) => Value.to_string_lossy().into_owned(),

		Err(_) => Fallback.to_string(),
	}
}

/// Prefixes, then the shell directory, then the base entries, each once.
fn Augment(Base:Vec<PathBuf>, Prefixes:&[PathBuf]) -> Vec<PathBuf> {

	let mut Out:Vec<PathBuf> = Vec::new();

	for Each in Prefixes {
		Push(&mut Out, Each);
	}

	if let Some(Directory) = Directory() {
		Push(&mut Out, &Directory);
	}

	for Each in Base {
		Push(&mut Out, &Each);
	}

	Out
}

/// Add one entry when it is not already present.
fn Push(Into:&mut Vec<PathBuf>, At:&Std_Path) {

	if !Into.iter().any(|Each| Each.as_path() == At) {
		Into.push(At.to_path_buf());
	}
}

/// The resolved shell path, when one is found beyond the bare name.
fn Found() -> Option<PathBuf> {

	#[cfg(windows)]
	{
		if let Some(Path) = crate::Runtime::Command::Resolve::Path("sh") {
			return Some(Path);
		}

		for Each in Git_Locations() {
			if Each.is_file() {
				return Some(Each);
			}
		}

		None
	}

	#[cfg(not(windows))]
	{
		None
	}
}

/// The standard Git for Windows shell locations, then the install roots
/// implied by any `git.exe` on `PATH`, in probe order.
#[cfg(windows)]
fn Git_Locations() -> Vec<PathBuf> {

	let mut Roots:Vec<PathBuf> = Vec::new();

	for Variable in
		["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "LOCALAPPDATA"]
	{
		let Some(Value) = std::env::var_os(Variable) else {
			continue;
		};

		let Base = PathBuf::from(Value);

		match Variable {
			"LOCALAPPDATA" => Roots.push(Base.join("Programs")),

			_ => Roots.push(Base),
		}
	}

	let mut Out:Vec<PathBuf> = Vec::new();

	for Root in &Roots {
		Out.push(Root.join("Git").join("usr").join("bin").join("sh.exe"));

		Out.push(Root.join("Git").join("bin").join("sh.exe"));
	}

	// A `git.exe` on `PATH` already names the install. Standard Git puts it in
	// `<root>/cmd` or `<root>/bin` (portable Git too), and some layouts under
	// `<root>/mingw64/bin`, so climb from the directory holding `git.exe` to
	// the install root and probe `<root>/usr/bin/sh.exe` and `<root>/bin/sh.exe`
	// at each level.
	if let Some(Base) = std::env::var_os("PATH") {
		for Directory in std::env::split_paths(&Base) {
			if !Directory.join("git.exe").is_file() {
				continue;
			}

			let mut Root = Directory;

			for _ in 0..4 {
				Out.push(Root.join("usr").join("bin").join("sh.exe"));

				Out.push(Root.join("bin").join("sh.exe"));

				match Root.parent() {
					Some(Parent) => Root = Parent.to_path_buf(),

					None => break,
				}
			}
		}
	}

	Out
}
