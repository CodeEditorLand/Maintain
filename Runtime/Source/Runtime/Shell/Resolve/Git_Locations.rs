//! # Runtime::Shell::Resolve::Git_Locations: the standard Git for Windows shell locations

/// The standard Git for Windows shell locations, then the install roots
/// implied by any `git.exe` on `PATH`, in probe order.
#[cfg(windows)]
pub(super) fn Fn() -> Vec<PathBuf> {
	let mut Roots: Vec<PathBuf> = Vec::new();

	for Variable in
		["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "LOCALAPPDATA"]
	{
		let Some(Value) = Hosted::Environment::Read::OS(Variable) else {
			continue;
		};

		let Base = PathBuf::from(Value);

		match Variable {
			"LOCALAPPDATA" => Roots.push(Base.join("Programs")),

			_ => Roots.push(Base),
		}
	}

	let mut Out: Vec<PathBuf> = Vec::new();

	for Root in &Roots {
		Out.push(Root.join("Git").join("usr").join("bin").join("sh.exe"));

		Out.push(Root.join("Git").join("bin").join("sh.exe"));
	}

	// A `git.exe` on `PATH` already names the install. Standard Git puts it in
	// `<root>/cmd` or `<root>/bin` (portable Git too), and some layouts under
	// `<root>/mingw64/bin`, so climb from the directory holding `git.exe` to
	// the install root and probe `<root>/usr/bin/sh.exe` and
	// `<root>/bin/sh.exe` at each level.
	if let Some(Base) = Hosted::Environment::Read::OS("PATH") {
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

use std::path::PathBuf;
