//! # Identity::Inventory: the inputs a build declares it read
//!
//! ## What this is
//!
//! The one list of everything the identity capture reads: the package and the
//! repository it belongs to, the files and directories it hashes, the
//! environment names it asks for - each with the class that says whether Cargo
//! or the caller sets it - the repository paths whose movement changes a
//! revision, and the paths whose absence is itself a fact.
//!
//! ## Why it exists
//!
//! Cargo invalidates a build script from `rerun-if-changed` directives, and the
//! identity is only correct if that list and the hashed list are the same list.
//! Holding the list as a value means the build script prints it and every
//! reader takes it as an argument, so a path cannot enter one and miss the
//! other. The package and the repository are declared here for the same reason
//! a path is: a snapshot that discovered its own repository could read a
//! checkout this list never named.
//!
//! ## What it refuses
//!
//! - A second list: no module below states a watched path or a read name of its
//!   own, and the readers take this value by signature.
//! - An absolute package path: package files are named relative to the package,
//!   so a moved checkout still names them. The one absolute file is the
//!   lockfile, which is the workspace's and sits above the package.
//! - An ignored file: the tree's own ignore rules decide what is source, and a
//!   path git ignores is not declared here either.
//! - A silent gap at the package root: every entry that exists is declared, so
//!   a change to one is watched. A file *created* at the root after this
//!   inventory was read is not watched until the build script runs again,
//!   because Cargo watches the paths a script names and the package directory
//!   cannot be named without also watching `Target/` - which every build
//!   writes, and which would rerun the script forever. That is the residual
//!   gap, stated rather than claimed closed.
//! - An unrecorded absence: a path that was looked for and not found is
//!   declared in `Absent`, because it is part of the identity and creating it
//!   moves the key. It is not watched: Cargo treats a declared path that does
//!   not exist as stale on every build, so a directive for one reruns the
//!   script forever - the same residual gap, from the other side.
//!
//! Implementation detail: `Root`, `Lockfile` and `Variable` are used by `Fn`
//! alone.

use std::path::{Path, PathBuf};

use FactoryMacro::T;

pub mod Class;

pub mod Directive;

pub mod Environment;

/// Everything one capture reads.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// The absolute package directory the capture reads from.
	pub Package:String,

	/// The absolute working tree of the repository the package belongs to, or
	/// the empty string when it belongs to none.
	pub Repository:String,

	/// Package-relative files the capture hashes, and the absolute lockfile
	/// when one was found.
	pub Files:Vec<String>,

	/// Package-relative directories the capture hashes through.
	pub Directories:Vec<String>,

	/// Environment names the capture asks for, with who sets each one.
	pub Environment:Vec<Environment::Struct>,

	/// Absolute repository paths whose movement changes the revision.
	pub References:Vec<String>,

	/// The absolute path of the workspace lockfile, when one exists.
	pub Lock:Option<String>,

	/// Absolute paths whose absence is part of the identity: creating one of
	/// them changes the build.
	pub Absent:Vec<String>,
}

/// The inventory of the package the caller names.
pub fn Fn(Package:&Path) -> super::Error::Result::Type<Struct> {
	let mut Files:Vec<String> = Vec::new();

	let mut Directories:Vec<String> = Vec::new();

	let mut References:Vec<String> = Vec::new();

	let Handle = git2::Repository::discover(Package).ok();

	let Workdir = Handle
		.as_ref()
		.and_then(|Each| Each.workdir())
		.map(|Each| Each.to_path_buf());

	let Prefix = match (
		&Workdir,
		Package.strip_prefix(Workdir.as_deref().unwrap_or(Package)),
	) {
		(Some(_), Ok(Each)) => Some(Each.to_path_buf()),

		_ => None,
	};

	let (Lock, Absent) = Lockfile(Package);

	let Entries = std::fs::read_dir(Package).map_err(|Each| {
		super::Error::Enum::IO(format!("{}: {Each}", Package.display()))
	})?;

	let mut Root:Vec<(String, bool)> = Vec::new();

	for Each in Entries {
		// An entry that cannot be read is a failure, not an omission: dropping
		// it would produce an inventory that claims to describe a directory it
		// could only partly see.
		let Each = Each.map_err(|Cause| {
			super::Error::Enum::IO(format!("{}: {Cause}", Package.display()))
		})?;

		let Name = Each.file_name().to_string_lossy().to_string();

		// The lockfile is declared once, from its own probe: either it was
		// found and is in `Files` below, or it was absent and is in `Absent`.
		match Name.as_str() {
			"Cargo.lock" => continue,

			_ => {},
		}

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

	match &Lock {
		Some(Each) => Files.push(Each.clone()),

		None => {},
	}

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
		Package:Package.display().to_string(),
		Repository:T!(Workdir.map(|Each| Each.display().to_string()) |> Default),
		Files,
		Directories,
		Environment:vec![
			Variable("TARGET", Class::Enum::Cargo),
			Variable("HOST", Class::Enum::Cargo),
			Variable("PROFILE", Class::Enum::Cargo),
			Variable("OPT_LEVEL", Class::Enum::Cargo),
			Variable("DEBUG", Class::Enum::Cargo),
			Variable("CARGO_CFG_PANIC", Class::Enum::Cargo),
			Variable("CARGO_CFG_TARGET_FEATURE", Class::Enum::Cargo),
			Variable("CARGO_ENCODED_RUSTFLAGS", Class::Enum::External),
			Variable("RUSTFLAGS", Class::Enum::External),
			Variable("RUSTC", Class::Enum::External),
		],
		References,
		Lock,
		Absent,
	})
}

/// One declared environment name, with the class that says who sets it.
fn Variable(Name:&str, Class:Class::Enum) -> Environment::Struct {
	Environment::Struct { Name:Name.to_string(), Class }
}

/// The nearest lockfile above the package, and every path probed without one.
///
/// The absent paths are part of the declaration rather than a second list:
/// creating one of them is a change to the resolution, so the identity that
/// stated its absence is no longer the identity of the build. The directive
/// writer does not watch them, because Cargo reruns forever on a declared path
/// that does not exist.
fn Lockfile(Package:&Path) -> (Option<String>, Vec<String>) {
	let mut At = Package.to_path_buf();

	let mut Absent:Vec<String> = Vec::new();

	loop {
		let Lock = At.join("Cargo.lock");

		match Lock.is_file() {
			true => return (Some(Lock.display().to_string()), Absent),

			false => Absent.push(Lock.display().to_string()),
		}

		match At.pop() {
			true => {},

			false => return (None, Absent),
		}
	}
}
