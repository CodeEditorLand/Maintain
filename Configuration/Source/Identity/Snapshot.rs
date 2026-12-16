//! # Identity::Snapshot: which source, exactly
//!
//! ## What this is
//!
//! The working tree as a value: the reference `HEAD` names, the commit it
//! resolves to, and the package-relative path and content digest of every file
//! whose working-tree bytes differ from that commit - read from the repository
//! and the package the inventory declares.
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
//! - A staging state: a path added to the index is the same source as one that
//!   was not, so the snapshot states bytes and never which side of the index
//!   they were on. A `git add` by another process must not move a build key.
//! - A path outside the package: another Element's file is not this build's
//!   source, so a status entry that does not strip to the package is skipped.
//! - An ignored file: the tree's own ignore rules decide what is source, and
//!   the capture reads the same rules git does.
//! - A silent empty commit: a repository with no commit yet states an empty
//!   commit, and the caller records the coverage it deserves.
//! - A discovered repository: the working tree is the one the inventory names,
//!   so this reader cannot snapshot a checkout the inventory never declared.
//!
//! Implementation detail: `File` and `Status` are used by `Fn` alone.

use std::path::{Path, PathBuf};

use FactoryMacro::T;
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

	/// Every path whose working-tree bytes differ from that commit, sorted.
	pub Changed:Vec<Entry::Struct>,
}

impl super::Canonical::sealed::Sealed for Struct {}

impl super::Canonical::Value for Struct {}

/// Read the working tree the inventory declares.
pub fn Fn(
	Inventory:&super::Inventory::Struct,
) -> super::Error::Result::Type<Struct> {
	let Package = PathBuf::from(&Inventory.Package);

	let Handle = match Inventory.Repository.is_empty() {
		true => {
			return Err(super::Error::Enum::Refused(
				"the inventory declares no repository to snapshot".to_string(),
			));
		},

		false => {
			Repository::open(&Inventory.Repository).map_err(|Each| {
				super::Error::Enum::Git(format!(
					"{} is not a repository the inventory can open: {Each}",
					Inventory.Repository
				))
			})?
		},
	};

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
				T!(Each.target().map(|Each| Each.to_string()) |> Default),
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

	let mut Changed:Vec<Entry::Struct> = Vec::new();

	for Each in Statuses.iter() {
		let Relative = match Each.path().ok().and_then(|At| Status(&Prefix, At))
		{
			Some(Each) => Each,

			None => continue,
		};

		Changed.push(Entry::Struct {
			Path:Relative.to_string_lossy().replace('\\', "/"),

			Digest:match Each.status().contains(Status::WT_DELETED) {
				true => None,

				false => File(&Package.join(&Relative))?,
			},
		});
	}

	Changed.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Ok(Struct { Reference, Commit, Changed })
}

/// The package-relative path of one status entry, or none when it is elsewhere.
fn Status(Prefix:&Path, At:&str) -> Option<PathBuf> {
	let Relative = Path::new(At).strip_prefix(Prefix).ok()?.to_path_buf();

	match Relative.as_os_str().is_empty() {
		true => None,

		false => Some(Relative),
	}
}

/// The digest of one file's working-tree bytes, or none when it is gone.
///
/// A path git lists can be absent by the time it is read - another process
/// deletes it, or it was staged and then removed. Absent is a fact the entry
/// can state; a permission or encoding failure is not, so only `NotFound`
/// becomes `None`.
fn File(At:&Path) -> super::Error::Result::Type<Option<super::Digest::Type>> {
	let Bytes = match std::fs::read(At) {
		Ok(Each) => Each,

		Err(Each) => {
			match Each.kind() {
				std::io::ErrorKind::NotFound => return Ok(None),

				_ => {
					return Err(super::Error::Enum::IO(format!(
						"{}: {Each}",
						At.display()
					)));
				},
			}
		},
	};

	Ok(Some(super::Digest::Type::Fn(&Bytes)))
}
