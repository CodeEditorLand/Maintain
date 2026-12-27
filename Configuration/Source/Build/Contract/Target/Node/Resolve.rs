//! # Build::Contract::Target::Node::Resolve: select the explicit or newest installed Node sidecar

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
	Root:&Path,

	Triple:&str,

	Requested:Option<&str>,
) -> Result<String, String> {
	let Requested = Requested.map(str::trim).filter(|Value| !Value.is_empty());

	match Requested {
		Some(Version) => {
			let Executable = super::Executable::Fn(Root, Triple, Version);

			match Executable.is_file() {
				true => Ok(Version.to_string()),

				false => Err(format!(
					"Node sidecar {Version} is not provisioned at {}; populate \
					 Element/SideCar/{Triple}/NODE/{Version} before building",
					Executable.display()
				)),
			}
		},

		None => {
			let Installed = super::Installed::Fn(Root, Triple);

			match Installed.last() {
				Some(Highest) => Ok(Highest.to_string()),

				None => Err(format!(
					"No Node sidecar is provisioned under {}; populate \
					 Element/SideCar/{Triple}/NODE/<major> with the host Node \
					 executable before building, or pass NODE_VERSION/--NodeVersion",
					Root.join("Element/SideCar").join(Triple).join("NODE").display()
				)),
			}
		},
	}
}

use std::path::Path;

#[cfg(test)]
mod Tests {
	use std::{
		path::{Path, PathBuf},
		sync::atomic::{AtomicUsize, Ordering},
	};

	use super::super::{Executable, Installed};
	use super::Fn;

	const TRIPLE:&str = "x86_64-pc-windows-msvc";

	/// A unique scratch Land root removed on drop.
	struct Temp {
		Root:PathBuf,
	}

	impl Temp {
		fn New(Name:&str) -> Self {
			static NEXT:AtomicUsize = AtomicUsize::new(0);

			let Root = std::env::temp_dir().join(format!(
				"land-sidecar-node-test-{}-{}-{Name}",
				std::process::id(),
				NEXT.fetch_add(1, Ordering::Relaxed)
			));

			let _ = std::fs::remove_dir_all(&Root);

			std::fs::create_dir_all(&Root).expect("scratch root");

			Self { Root }
		}

		fn Provision(&self, Version:&str) {
			let At = Executable::Fn(&self.Root, TRIPLE, Version);

			if let Some(Parent) = At.parent() {
				std::fs::create_dir_all(Parent).expect("runtime directory");
			}

			std::fs::write(&At, b"node").expect("runtime binary");
		}
	}

	impl Drop for Temp {
		fn drop(&mut self) {
			let _ = std::fs::remove_dir_all(&self.Root);
		}
	}

	#[test]
	fn installed_majors_sort_numerically_and_skip_empty_directories() {
		let Scratch = Temp::New("installed");

		for Version in ["9", "22", "24", "not-a-major"] {
			Scratch.Provision(Version);
		}

		std::fs::create_dir_all(
			Scratch.Root.join("Element/SideCar").join(TRIPLE).join("NODE/25"),
		)
		.expect("empty major directory");

		assert_eq!(Installed::Fn(&Scratch.Root, TRIPLE), vec![9, 22, 24]);
	}

	#[test]
	fn unspecified_selects_the_highest_installed_major_numerically() {
		let Scratch = Temp::New("newest");

		for Version in ["9", "22", "24"] {
			Scratch.Provision(Version);
		}

		assert_eq!(Fn(&Scratch.Root, TRIPLE, None).unwrap(), "24");

		assert_eq!(Fn(&Scratch.Root, TRIPLE, Some("  ")).unwrap(), "24");
	}

	#[test]
	fn explicit_version_wins_over_the_newest_installed() {
		let Scratch = Temp::New("explicit");

		for Version in ["22", "24"] {
			Scratch.Provision(Version);
		}

		assert_eq!(Fn(&Scratch.Root, TRIPLE, Some("22")).unwrap(), "22");
	}

	#[test]
	fn missing_explicit_version_is_refused_by_name_and_path() {
		let Scratch = Temp::New("missing-explicit");

		Scratch.Provision("24");

		let Message = Fn(&Scratch.Root, TRIPLE, Some("21")).unwrap_err();

		assert!(Message.contains("Node sidecar 21 is not provisioned"), "{Message}");

		assert!(Message.contains("NODE/21"), "{Message}");

		assert!(
			Message.contains(&Executable::Fn(&Scratch.Root, TRIPLE, "21").display().to_string()),
			"{Message}"
		);
	}

	#[test]
	fn missing_installed_runtime_is_refused_clearly() {
		let Scratch = Temp::New("missing-installed");

		let Message = Fn(&Scratch.Root, TRIPLE, None).unwrap_err();

		assert!(Message.contains("No Node sidecar is provisioned"), "{Message}");

		assert!(Message.contains("NODE_VERSION"), "{Message}");
	}

	#[test]
	fn executable_uses_the_host_layout() {
		let Root = Path::new("C:/Land");

		let Executable = Executable::Fn(Root, TRIPLE, "24");

		assert!(Executable.starts_with(Root.join("Element/SideCar").join(TRIPLE).join("NODE/24")));

		#[cfg(windows)]
		assert_eq!(Executable.file_name().unwrap(), "node.exe");

		#[cfg(not(windows))]
		assert_eq!(Executable.file_name().unwrap(), "node");
	}
}
