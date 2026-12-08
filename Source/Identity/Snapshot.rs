//! # Identity::Snapshot: which source, exactly
//!
//! ## What this is
//!
//! The working tree as a value: the reference `HEAD` names, the commit it
//! resolves to, and the package-relative path and content digest of every file
//! whose working-tree bytes differ from that commit, split into the ones git
//! tracks and the ones it does not.
//!
//! ## Why it exists
//!
//! A commit is not a source. An uncommitted edit, a staged-but-unwritten change
//! and an untracked file are all part of what the compiler read, and a snapshot
//! that named only the commit would report one revision for two different
//! sources. Hashing the bytes of the paths that differ is what makes a dirty
//! tree distinguishable from another dirty tree, and restoring the bytes
//! restores the revision.
//!
//! ## What it refuses
//!
//! - A modification time: two checkouts of one byte sequence would differ.
//! - A path outside the package: another Element's file is not this build's
//!   source, so a status entry that does not strip to the package is skipped.
//! - An ignored file: the tree's own ignore rules decide what is source, and
//!   the capture reads the same rules git does.
//! - A silent empty commit: a repository with no commit yet states an empty
//!   commit, and the caller records the coverage it deserves.
//!
//! Implementation detail: `File` and `Status` are used by `Fn` alone.

use std::path::{Path, PathBuf};

use sha2::{Digest as _, Sha256};
use git2::{Repository, Status, StatusOptions};

pub mod Digest;

pub mod Entry;

/// The source of one build, as a value.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// The reference `HEAD` names, or `HEAD` itself when it is detached.
	pub Reference:String,

	/// The commit the reference resolves to, or the empty string when unborn.
	pub Commit:String,

	/// Every tracked path whose working-tree bytes differ from the commit.
	pub Dirty:Vec<Entry::Struct>,

	/// Every path the tree does not ignore and the index does not hold.
	pub Untracked:Vec<Entry::Struct>,
}

/// Read the working tree of the package the build script runs in.
pub fn Fn() -> super::Error::Result::Type<Struct> {
	let Package = std::env::current_dir().map_err(|Each| {
		super::Error::Enum::IO(format!(
			"the package directory is unreadable: {Each}"
		))
	})?;

	let Handle = Repository::discover(&Package).map_err(|Each| {
		super::Error::Enum::Git(format!(
			"no repository above {}: {Each}",
			Package.display()
		))
	})?;

	let Workdir = match Handle.workdir() {
		Some(Each) => Each.to_path_buf(),

		None => {
			return Err(super::Error::Enum::Refused(
				"a bare repository has no working tree to snapshot".to_string(),
			));
		},
	};

	let Prefix:PathBuf = match Package.strip_prefix(&Workdir) {
		Ok(Each) => Each.to_path_buf(),

		Err(_) => {
			return Err(super::Error::Enum::Refused(format!(
				"{} is outside the repository's working tree",
				Package.display()
			)));
		},
	};

	let (Reference, Commit) = match Handle.head() {
		Ok(Each) => {
			(
				Each.symbolic_target()
					.ok()
					.flatten()
					.unwrap_or("HEAD")
					.to_string(),
				Each.target().map(|Each| Each.to_string()).unwrap_or_default(),
			)
		},

		Err(_) => ("HEAD".to_string(), String::new()),
	};

	let mut Options = StatusOptions::new();

	Options
		.include_untracked(true)
		.recurse_untracked_dirs(true)
		.include_ignored(false)
		.update_index(false);

	let Statuses = Handle.statuses(Some(&mut Options)).map_err(|Each| {
		super::Error::Enum::Git(format!(
			"the working tree's status is unreadable: {Each}"
		))
	})?;

	let mut Dirty:Vec<Entry::Struct> = Vec::new();

	let mut Untracked:Vec<Entry::Struct> = Vec::new();

	for Each in Statuses.iter() {
		let Relative = match Each.path().ok().and_then(|At| Status(&Prefix, At))
		{
			Some(Each) => Each,

			None => continue,
		};

		let One = Entry::Struct {
			Path:Relative.to_string_lossy().replace('\\', "/"),

			Digest:match Each.status().contains(Status::WT_DELETED) {
				true => None,

				false => Some(File(&Package.join(&Relative))?),
			},
		};

		match Each.status().contains(Status::WT_NEW) {
			true => Untracked.push(One),

			false => Dirty.push(One),
		}
	}

	Dirty.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Untracked.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Ok(Struct { Reference, Commit, Dirty, Untracked })
}

/// The package-relative path of one status entry, or none when it is elsewhere.
fn Status(Prefix:&Path, At:&str) -> Option<PathBuf> {
	let Relative = Path::new(At).strip_prefix(Prefix).ok()?.to_path_buf();

	match Relative.as_os_str().is_empty() {
		true => None,

		false => Some(Relative),
	}
}

/// The digest of one file's working-tree bytes.
fn File(At:&Path) -> super::Error::Result::Type<String> {
	let Bytes = std::fs::read(At).map_err(|Each| {
		super::Error::Enum::IO(format!("{}: {Each}", At.display()))
	})?;

	Ok(super::Hex::Fn(Sha256::digest(&Bytes).as_slice()))
}
