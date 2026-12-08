//! # Identity::Inventory: the inputs a build declares it read
//!
//! ## What this is
//!
//! The one list of everything the identity capture reads: the files and
//! directories it hashes, the environment names it asks for, and the repository
//! paths whose movement changes a revision.
//!
//! ## Why it exists
//!
//! Cargo invalidates a build script from `rerun-if-changed` directives, and the
//! identity is only correct if that list and the hashed list are the same list.
//! Holding the list as a value means the build script prints it and the capture
//! reads it, so a path cannot enter one and miss the other - and a test can
//! assert the two agree.
//!
//! ## What it refuses
//!
//! - A second list: no module below states a watched path of its own.
//! - An absolute package path: package files are named relative to the package,
//!   so a moved checkout still names them.
//! - An ignored file: the tree's own ignore rules decide what is source, and a
//!   path git ignores is not declared here either.
//! - A silent gap: a directory whose ignore state cannot be read is declared
//!   anyway, because watching too much costs a rebuild and watching too little
//!   costs correctness.
//!
//! Implementation detail: `Package`, `Lockfile`, `GitDir` and `Root` are used
//! by `Fn` alone.

use std::path::{Path, PathBuf};

pub mod Directive;

/// Everything one capture reads.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Package-relative files the capture hashes.
	pub Files:Vec<String>,

	/// Package-relative directories the capture hashes through.
	pub Directories:Vec<String>,

	/// Environment names the capture asks for.
	pub Environment:Vec<String>,

	/// Absolute repository paths whose movement changes the revision.
	pub References:Vec<String>,

	/// The absolute path of the workspace lockfile the capture hashes.
	pub Lock:String,
}

/// The inventory of the package the build script runs in.
pub fn Fn() -> super::Error::Result::Type<Struct> {
	let Package = Package()?;

	let mut Files:Vec<String> = Vec::new();

	let mut Directories:Vec<String> = Vec::new();

	let mut References:Vec<String> = Vec::new();

	let Handle = git2::Repository::discover(&Package).ok();

	let Workdir = Handle
		.as_ref()
		.and_then(|Each| Each.workdir())
		.map(|Each| Each.to_path_buf());

	let Prefix = match (
		&Workdir,
		Package.strip_prefix(Workdir.as_deref().unwrap_or(&Package)),
	) {
		(Some(_), Ok(Each)) => Some(Each.to_path_buf()),

		_ => None,
	};

	let Entries = std::fs::read_dir(&Package).map_err(|Each| {
		super::Error::Enum::IO(format!("{}: {Each}", Package.display()))
	})?;

	let mut Root:Vec<(String, bool)> = Vec::new();

	for Each in Entries.flatten() {
		let Name = Each.file_name().to_string_lossy().to_string();

		let At = match &Prefix {
			Some(Each) => Each.join(&Name),

			None => PathBuf::from(&Name),
		};

		let Ignored = match &Handle {
			Some(Each) => Each.is_path_ignored(&At).unwrap_or(false),

			None => false,
		};

		match Ignored {
			true => continue,

			false => {},
		}

		Root.push((Name, Each.path().is_dir()));
	}

	Root.sort();

	for (Name, IsDir) in Root {
		match IsDir {
			true => Directories.push(Name),

			false => Files.push(Name),
		}
	}

	Files.push(Lockfile(&Package)?.display().to_string());

	let Lock = Files.last().cloned().unwrap_or_default();

	match &Handle {
		Some(Each) => {
			let At = Each.path();

			for Each in ["HEAD", "refs", "packed-refs", "index"] {
				References.push(At.join(Each).display().to_string());
			}
		},

		None => {},
	}

	Ok(Struct {
		Files,
		Directories,
		Environment:vec![
			"TARGET".to_string(),
			"HOST".to_string(),
			"PROFILE".to_string(),
			"OPT_LEVEL".to_string(),
			"DEBUG".to_string(),
			"CARGO_CFG_PANIC".to_string(),
			"CARGO_CFG_TARGET_FEATURE".to_string(),
			"CARGO_ENCODED_RUSTFLAGS".to_string(),
			"RUSTFLAGS".to_string(),
		],
		References,
		Lock,
	})
}

/// The package directory the build script runs in.
fn Package() -> super::Error::Result::Type<PathBuf> {
	std::env::current_dir().map_err(|Each| {
		super::Error::Enum::IO(format!(
			"the package directory is unreadable: {Each}"
		))
	})
}

/// The nearest lockfile above the package, which is the workspace's.
fn Lockfile(Package:&Path) -> super::Error::Result::Type<PathBuf> {
	let mut At = Package.to_path_buf();

	loop {
		let Lock = At.join("Cargo.lock");

		match Lock.is_file() {
			true => return Ok(Lock),

			false => {},
		}

		match At.pop() {
			true => {},

			false => {
				return Err(super::Error::Enum::Refused(
					"no Cargo.lock above the package, so no resolution can be \
					 named"
						.to_string(),
				));
			},
		}
	}
}
