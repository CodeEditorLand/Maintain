//! # BuildTarget::Node::Resolve: select the explicit or newest installed Node sidecar

/// Resolve the Node major a build stages.
///
/// An explicit, non-empty `Requested` version wins when that runtime is
/// provisioned. An absent or blank request selects the highest installed
/// SideCar major numerically.
///
/// # Errors
///
/// Returns a refusal naming the requested version and expected executable when
/// that runtime is not provisioned, or naming the SideCar directory when no
/// runtime is installed and none was requested.
pub fn Fn(
	Root: &Path,

	Triple: &str,

	Requested: Option<&str>,
) -> Result<String, String> {
	let Requested = Requested.map(str::trim).filter(|Value| !Value.is_empty());

	match Requested {
		Some(Version) => {
			let Executable = super::Executable::Fn(Root, Triple, Version);

			match Executable.is_file() {
				true => Ok(Version.to_string()),

				false => {
					Err(format!(
						"Node sidecar {Version} is not provisioned at {}; populate \
					 Element/SideCar/{Triple}/NODE/{Version} before building",
						Executable.display()
					))
				},
			}
		},

		None => {
			let Installed = super::Installed::Fn(Root, Triple);

			match Installed.last() {
				Some(Highest) => Ok(Highest.to_string()),

				None => {
					Err(format!(
						"No Node sidecar is provisioned under {}; populate \
					 Element/SideCar/{Triple}/NODE/<major> with the host Node \
					 executable before building, or pass NODE_VERSION/--NodeVersion",
						Root.join("Element/SideCar")
							.join(Triple)
							.join("NODE")
							.display()
					))
				},
			}
		},
	}
}

use std::path::Path;

#[cfg(test)]
mod Tests {
	use std::path::{Path, PathBuf};

	use super::{
		super::{Executable, Installed},
		Fn,
	};

	const TRIPLE: &str = "x86_64-pc-windows-msvc";

	/// One unique scratch Land root, removed at the end of the test.
	fn Scratch_Root(Name: &str) -> PathBuf {
		TestSupport::Scratch::Dir::Fn("land-sidecar-node", Name)
	}

	fn Provision(Root: &Path, Version: &str) {
		let At = Executable::Fn(Root, TRIPLE, Version);

		if let Some(Parent) = At.parent() {
			std::fs::create_dir_all(Parent).expect("runtime directory");
		}

		std::fs::write(&At, b"node").expect("runtime binary");
	}

	#[test]
	fn installed_majors_sort_numerically_and_skip_empty_directories() {
		let Scratch = Scratch_Root("installed");

		for Version in ["9", "22", "24", "not-a-major"] {
			Provision(&Scratch, Version);
		}

		std::fs::create_dir_all(
			Scratch.join("Element/SideCar").join(TRIPLE).join("NODE/25"),
		)
		.expect("empty major directory");

		assert_eq!(Installed::Fn(&Scratch, TRIPLE), vec![9, 22, 24]);

		TestSupport::Scratch::Clean::Fn(&Scratch);
	}

	#[test]
	fn unspecified_selects_the_highest_installed_major_numerically() {
		let Scratch = Scratch_Root("newest");

		for Version in ["9", "22", "24"] {
			Provision(&Scratch, Version);
		}

		assert_eq!(Fn(&Scratch, TRIPLE, None).unwrap(), "24");

		assert_eq!(Fn(&Scratch, TRIPLE, Some("  ")).unwrap(), "24");

		TestSupport::Scratch::Clean::Fn(&Scratch);
	}

	#[test]
	fn explicit_version_wins_over_the_newest_installed() {
		let Scratch = Scratch_Root("explicit");

		for Version in ["22", "24"] {
			Provision(&Scratch, Version);
		}

		assert_eq!(Fn(&Scratch, TRIPLE, Some("22")).unwrap(), "22");

		TestSupport::Scratch::Clean::Fn(&Scratch);
	}

	#[test]
	fn missing_explicit_version_is_refused_by_name_and_path() {
		let Scratch = Scratch_Root("missing-explicit");

		Provision(&Scratch, "24");

		let Message = Fn(&Scratch, TRIPLE, Some("21")).unwrap_err();

		assert!(
			Message.contains("Node sidecar 21 is not provisioned"),
			"{Message}"
		);

		assert!(Message.contains("NODE/21"), "{Message}");

		assert!(
			Message.contains(
				&Executable::Fn(&Scratch, TRIPLE, "21").display().to_string()
			),
			"{Message}"
		);

		TestSupport::Scratch::Clean::Fn(&Scratch);
	}

	#[test]
	fn missing_installed_runtime_is_refused_clearly() {
		let Scratch = Scratch_Root("missing-installed");

		let Message = Fn(&Scratch, TRIPLE, None).unwrap_err();

		assert!(
			Message.contains("No Node sidecar is provisioned"),
			"{Message}"
		);

		assert!(Message.contains("NODE_VERSION"), "{Message}");

		TestSupport::Scratch::Clean::Fn(&Scratch);
	}

	#[test]
	fn executable_uses_the_host_layout() {
		let Root = Path::new("C:/Land");

		let Executable = Executable::Fn(Root, TRIPLE, "24");

		assert!(Executable.starts_with(
			Root.join("Element/SideCar").join(TRIPLE).join("NODE/24")
		));

		#[cfg(windows)]
		assert_eq!(Executable.file_name().unwrap(), "node.exe");

		#[cfg(not(windows))]
		assert_eq!(Executable.file_name().unwrap(), "node");
	}
}
