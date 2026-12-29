//! # Repository::Gitlink::Sync::Pin: record each moved submodule's gitlink in the index
//!
//! ## Contract
//!
//! - `Fn(Root: &Path, Whole: bool, DryRun: bool) -> Type<()>`: for every
//!   repository in scope, sorted deepest-first, rewrite that repository's index
//!   gitlink for each initialised submodule whose `HEAD` differs and whose
//!   commit the remote serves.
//! - `Served::Fn(Handle: &git2::Repository, URL: &str, Wanted: git2::Oid) ->
//!   Result<bool, String>`: connect anonymously to `URL` with the crate
//!   credentials and return whether any advertised ref has `Wanted`.
//! - `MUST` process repositories deepest-first so a child is pinned before its
//!   parent (mechanism: sort by `Depth::Fn` descending).
//! - `MUST NOT` add an index entry when `DryRun` is true (mechanism: early
//!   `continue` before `Index.add`).
//! - `MUST NOT` pin a commit the remote does not serve or cannot verify
//!   (mechanism: `match Served::Fn` with `Ok(false)`/`Err` early `continue`).
//! - Refuses a missing remote URL by warning and skipping that submodule
//!   (mechanism: `Let_Some` on the URL).
//! - Refuses index read/write or entry-add failure as `Enum::Git` (mechanism:
//!   `Result` via `map_err` and `?`).
//!
//! ## Limits
//!
//! - Does not choose a remote tip; it records the submodule's current `HEAD`
//!   only when that commit is served.
//! - Does not pin a repository with no declared submodules and does not count
//!   it as skipped.
//! - Does not leave the index untouched on `DryRun`: `Index.write()` still runs
//!   for repositories that declare submodules, though no entry is added.
//! - Does not continue the pass after an index read/write or entry-add error;
//!   those return `Err`.
//! - Does not report a repository whose handle cannot be opened; it is skipped
//!   silently.
//!
//! Cohesive mechanism: `Fn` and `Served::Fn` share the pin-verification path;
//! `Served::Fn` is called only by `Fn`.
//!
//! Implementation detail: `Link::Const` is a private constant used only by
//! `Fn`.

pub mod Served {
	//! # Repository::Gitlink::Sync::Pin::Served: whether a remote can serve one commit
	//!
	//! ## Contract
	//!
	//! - `Fn(Handle: &git2::Repository, URL: &str, Wanted: git2::Oid) ->
	//!   Result<bool, String>`: connect to `URL` anonymously with the crate
	//!   credentials and return whether any advertised ref has `Wanted`.
	//! - Falls back to `git ls-remote` through `Runtime::Command` when the
	//!   libgit2 SSH transport fails (for example when libssh2 cannot select
	//!   the host key type the remote advertises).
	//! - Refuses an unreachable or unreadable remote as `Err(String)`
	//!   (mechanism: `Result` via `map_err` and `?`).
	//!
	//! ## Limits
	//!
	//! - Does not fetch objects; it only inspects the advertised refs.
	//! - Does not distinguish branches, tags or other refs.
	//! - The fallback trusts the host's `git` executable and its SSH setup.

	/// Whether any advertised ref of the remote has `Wanted`.
	///
	/// # Errors
	///
	/// Returns the libgit2 error text when the anonymous remote cannot be
	/// created, connected or listed.
	pub fn Fn(
		Handle:&git2::Repository,

		URL:&str,

		Wanted:git2::Oid,
	) -> Result<bool, String> {
		let Direct = (|| -> Result<bool, git2::Error> {
			let mut Remote = Handle.remote_anonymous(URL)?;

			Remote.connect_auth(
				git2::Direction::Fetch,
				Some(crate::Repository::RemoteAccess::Auth::Credentials::Fn()),
				None,
			)?;

			Ok(Remote.list()?.iter().any(|Each| Each.oid() == Wanted))
		})();

		match Direct {
			Ok(Found) => Ok(Found),

			Err(Cause) if Cause.class() == git2::ErrorClass::Ssh => {
				let Done = crate::Runtime::Command::Run::Fn(
					"git",
					&["ls-remote", URL],
					Handle.workdir().unwrap_or_else(|| Handle.path()),
				)
				.map_err(|Each| Each.to_string())?;

				if Done.Code != 0 {
					return Err(Cause.to_string());
				}

				let Hex = Wanted.to_string();

				Ok(Done.Stdout.lines().any(|Line| {
					Line.split_whitespace().next() == Some(Hex.as_str())
				}))
			},

			Err(Cause) => Err(Cause.to_string()),
		}
	}
}

pub mod Link;

/// Rewrite the moved submodule gitlinks this repository's index records.
///
/// # Errors
///
/// Returns `Enum::Git` when the scope or a submodule list cannot be read, or
/// when an index cannot be read, written or updated.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	// Each repository in the scope writes only its own index; the sort below
	// decides the order.
	let mut Tree = crate::Repository::Read::Locate::Scope::Fn(Root, Whole)?;

	// Bottom-up: the deepest repository is pinned before the repository that
	// records it, so a tree-wide run stages the chain in the order a commit
	// has to follow - the child first, then the parent that names its commit.
	Tree.sort_by(|Left, Right| {
		Depth::Fn(&Right.Path)
			.cmp(&Depth::Fn(&Left.Path))
			.then_with(|| Left.Path.cmp(&Right.Path))
	});

	Report::Line(Word::Submodule, &["pin"]);

	let mut Pinned = 0usize;

	let mut Already = 0usize;

	let mut Unpushed = 0usize;

	let mut Unverified = 0usize;

	let mut Skipped = 0usize;

	for Each in &Tree {
		let Handle = M!(Take_Ok_Or(
			git2::Repository::open(&Each.Path),
			Found,
			_,
			continue
		));

		let Declared =
			crate::Repository::Gitlink::Declare::Submodules::Fn(Each)?;

		if Declared.is_empty() {
			continue;
		}

		let mut Index = Handle.index().map_err(|Cause| {
			Enum::Git(format!("index {}: {}", Each.Name, Cause))
		})?;

		for Sub in Declared.iter().filter(|Sub| Sub.Initialised) {
			let At = Each.Path.join(&Sub.Path);

			let Inner =
				M!(Take_Ok_Or(git2::Repository::open(&At), Found, _, {
					Skipped += 1;

					continue;
				}));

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

			let URL = M!(Let_Some(
				crate::Repository::RemoteAccess::Access::Remote::URL::Fn(
					&Inner, "Source"
				)
				.or_else(|| {
					Some(Sub.URL.clone()).filter(|Each| !Each.is_empty())
				}),
				URL,
				{
					Skipped += 1;

					Report::Warn(
						&At.display().to_string(),
						Word::Submodule,
						"no remote to verify the commit against",
					);

					continue;
				}
			));

			if DryRun {
				Pinned += 1;

				Report::Detail(
					Word::Submodule,
					&[
						&Each.Name,
						&Sub.Path.display().to_string(),
						&format!(
							"would pin {}",
							crate::Repository::Read::Walk::Short::Fn(Head)
						),
					],
				);

				continue;
			}

			match Served::Fn(&Inner, &URL, Head) {
				Ok(false) => {
					Unpushed += 1;

					Report::Warn(
						&At.display().to_string(),
						Word::Submodule,
						&format!(
							"{} is not on {} - push it first",
							crate::Repository::Read::Walk::Short::Fn(Head),
							URL
						),
					);

					continue;
				},

				Err(Why) => {
					Unverified += 1;

					Report::Warn(
						&At.display().to_string(),
						Word::Submodule,
						&format!(
							"cannot verify {}: {}",
							crate::Repository::Read::Walk::Short::Fn(Head),
							Why
						),
					);

					continue;
				},

				Ok(true) => {},
			}

			Index
				.add(&git2::IndexEntry {
					ctime:git2::IndexTime::new(0, 0),

					dev:0,

					file_size:0,

					flags:0,

					flags_extended:0,

					gid:0,

					id:Head,

					ino:0,

					mode:Link::Const,

					mtime:git2::IndexTime::new(0, 0),

					path:Sub.Path.to_string_lossy().as_bytes().to_vec(),

					uid:0,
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
						Old.map(crate::Repository::Read::Walk::Short::Fn)
							.unwrap_or_else(|| "unset".to_string()),
						crate::Repository::Read::Walk::Short::Fn(Head)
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
			crate::Runtime::Report::Phase::Fn(DryRun, "to pin", "pinned"),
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

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Repository::Read::Walk::Depth,
	Runtime::Report,
};
