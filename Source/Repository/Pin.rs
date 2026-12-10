//! # Repository::Pin: record each moved submodule's gitlink in the index
//!
//! ## What this is
//!
//! The `Pin` operation: for the repository that owns the root, every
//! initialised submodule whose `HEAD` differs from the gitlink that repository
//! records gets that gitlink rewritten to the submodule's own commit - but only
//! when the submodule's remote can serve that commit.
//!
//! One repository, not the tree below it. An index belongs to the repository
//! that owns it, and a pass that walked the tree would write Element's index
//! while a commit was being made in Land - so the pins appeared in the wrong
//! repository, and a parent's commit staged a child's work. Each hook pins its
//! own children; the chain advances one repository at a time.
//!
//! ## Why it exists
//!
//! `.gitmodules` here carries `ignore = all`, which is what keeps a vendored
//! fork's constant gitlink churn out of `git status`. The cost is that a
//! pointer only ever moves when something moves it explicitly, so a commit can
//! record a stale gitlink and the parent then builds the wrong bytes.
//!
//! The `pre-commit` hook used to do this in shell, and its parser matched
//! `path = ...` at column zero - while `Repository Modules` writes the
//! canonical form with a tab in front of every key. The hook therefore matched
//! no section at all and silently pinned nothing, which is worse than no hook:
//! the commit succeeded and the drift stayed. Reading `.gitmodules` through
//! libgit2's own parser is what makes the pass indifferent to indentation.
//!
//! ## What it refuses
//!
//! - A phantom pin: a commit the remote does not serve is reported and the
//!   gitlink is left alone, because GitHub aborts the parent push on a
//!   submodule path whose commit it cannot serve.
//! - A guessed pin: a commit is never replaced by an older remote tip - the
//!   parent would record code the submodule is not on.
//! - A process: `.gitmodules` is read with `git2::Config`, the remote is asked
//!   over libgit2's own transport, and the gitlink is written into the index
//!   directly - no `git ls-remote`, no `git update-index`.
//! - A write on `--DryRun`: the plan is printed and no index is touched.
//! - A repository with no submodules: counted and skipped.
//! - A tree: the pass touches the index of the repository that owns `Root`,
//!   never the index of a repository below it.
//!
//! Implementation detail: `Depth`, `Source`, `Served` and `Short` are used by
//! `Fn` alone.

use std::path::Path;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report::{self, Word},
};

/// The mode every gitlink entry carries.
const Link:u32 = 0o160000;

/// Rewrite the moved submodule gitlinks this repository's index records.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	// The repository that owns the root, and nothing below it: a tree-wide
	// pass writes an index that belongs to another repository.
	let mut Tree = crate::Repository::Scope::Fn(Root, Whole)?;

	// Bottom-up: the deepest repository is pinned before the repository that
	// records it, so a tree-wide run stages the chain in the order a commit
	// has to follow - the child first, then the parent that names its commit.
	Tree.sort_by(|Left, Right| {
		Depth(&Right.Path)
			.cmp(&Depth(&Left.Path))
			.then_with(|| Left.Path.cmp(&Right.Path))
	});

	Report::Line(Word::Submodule, &["pin"]);

	let mut Pinned = 0usize;

	let mut Already = 0usize;

	let mut Unpushed = 0usize;

	let mut Unverified = 0usize;

	let mut Skipped = 0usize;

	for Each in &Tree {
		let Handle = match git2::Repository::open(&Each.Path) {
			Ok(Found) => Found,

			Err(_) => continue,
		};

		let Declared = crate::Repository::Submodules::Fn(Each)?;

		if Declared.is_empty() {
			continue;
		}

		let mut Index = Handle.index().map_err(|Cause| {
			Enum::Git(format!("index {}: {}", Each.Name, Cause))
		})?;

		for Sub in Declared.iter().filter(|Sub| Sub.Initialised) {
			let At = Each.Path.join(&Sub.Path);

			let Inner = match git2::Repository::open(&At) {
				Ok(Found) => Found,

				Err(_) => {
					Skipped += 1;

					continue;
				},
			};

			let Head = match Inner
				.head()
				.ok()
				.and_then(|Each| Each.peel_to_commit().ok())
			{
				Some(Found) => Found.id(),

				None => {
					Skipped += 1;

					continue;
				},
			};

			let Old = Index.get_path(&Sub.Path, 0).map(|Entry| Entry.id);

			if Old == Some(Head) {
				Already += 1;

				continue;
			}

			let Some(Url) = Source(&Inner).or_else(|| {
				Some(Sub.URL.clone()).filter(|Each| !Each.is_empty())
			}) else {
				Skipped += 1;

				Report::Warn(
					&At.display().to_string(),
					Word::Submodule,
					"no remote to verify the commit against",
				);

				continue;
			};

			if DryRun {
				Pinned += 1;

				Report::Detail(
					Word::Submodule,
					&[
						&Each.Name,
						&Sub.Path.display().to_string(),
						&format!("would pin {}", Short(Head)),
					],
				);

				continue;
			}

			match Served(&Inner, &Url, Head) {
				Ok(false) => {
					Unpushed += 1;

					Report::Warn(
						&At.display().to_string(),
						Word::Submodule,
						&format!(
							"{} is not on {} - push it first",
							Short(Head),
							Url
						),
					);

					continue;
				},

				Err(Why) => {
					Unverified += 1;

					Report::Warn(
						&At.display().to_string(),
						Word::Submodule,
						&format!("cannot verify {}: {}", Short(Head), Why),
					);

					continue;
				},

				Ok(true) => {},
			}

			Index
				.add(&git2::IndexEntry {
					ctime:git2::IndexTime::new(0, 0),

					mtime:git2::IndexTime::new(0, 0),

					dev:0,

					ino:0,

					mode:Link,

					uid:0,

					gid:0,

					file_size:0,

					id:Head,

					flags:0,

					flags_extended:0,

					path:Sub.Path.to_string_lossy().as_bytes().to_vec(),
				})
				.map_err(|Cause| {
					Enum::Git(format!("add {}: {}", Sub.Path.display(), Cause))
				})?;

			Pinned += 1;

			Report::Detail(
				Word::Submodule,
				&[
					&Each.Name,
					&Sub.Path.display().to_string(),
					&format!(
						"pinned {} -> {}",
						Old.map(Short).unwrap_or_else(|| "unset".to_string()),
						Short(Head)
					),
				],
			);
		}

		Index.write().map_err(|Cause| {
			Enum::Git(format!("write index {}: {}", Each.Name, Cause))
		})?;
	}

	Report::Detail(
		Word::Done,
		&[
			&Pinned.to_string(),
			match DryRun {
				true => "to pin",

				false => "pinned",
			},
			&Already.to_string(),
			"already",
			&Unpushed.to_string(),
			"not on the remote",
			&Unverified.to_string(),
			"unverified",
			&Skipped.to_string(),
			"skipped",
		],
	);

	Ok(())
}

/// The `Source` remote's URL, when the submodule carries one.
fn Source(Handle:&git2::Repository) -> Option<String> {
	Handle
		.find_remote("Source")
		.ok()
		.and_then(|Each| Each.url().ok().map(str::to_string))
}

/// How deep `At` sits, counted in path components.
fn Depth(At:&Path) -> usize { At.components().count() }

/// Whether the remote serves `Wanted` on any branch.
fn Served(
	Handle:&git2::Repository,

	Url:&str,

	Wanted:git2::Oid,
) -> Result<bool, String> {
	let mut Remote =
		Handle.remote_anonymous(Url).map_err(|Cause| Cause.to_string())?;

	let mut Callbacks = git2::RemoteCallbacks::new();

	Callbacks.credentials(|_Url, Username, Allowed| {
		if Allowed.contains(git2::CredentialType::SSH_KEY) {
			return git2::Cred::ssh_key_from_agent(Username.unwrap_or("git"));
		}

		git2::Cred::default()
	});

	Remote
		.connect_auth(git2::Direction::Fetch, Some(Callbacks), None)
		.map_err(|Cause| Cause.to_string())?;

	let Served = Remote
		.list()
		.map_err(|Cause| Cause.to_string())?
		.iter()
		.any(|Each| Each.oid() == Wanted);

	Ok(Served)
}

/// The short form of a commit, for a report line.
fn Short(Id:git2::Oid) -> String { Id.to_string()[..7].to_string() }
