//! # Repository::RemoteAccess::Auth::Configure: the `Source` remote, spelled one way
//!
//! ## Contract
//!
//! - `Fn(Root, Whole, DryRun) -> Type<()>`: for every repository in
//!   `Scope::Fn`, resolves the URL from `Source` or `origin` (`Held::Fn`),
//!   normalises it (`URL::Normalise::Fn`, falling back to trimmed text), names
//!   it `Source` when `Owns::Fn` says ours else `Parent`, removes `origin`,
//!   sets the remote URL, writes publishing defaults with `Adopt::Fn`, and adds
//!   `Parent` from cached `Parent.Owner`/`Parent.Name` when absent.
//! - `MUST NOT` rename `origin` to `Source` when the owner is not ours
//!   (mechanism: `Owns::Fn` decides `Name`).
//! - `MUST NOT` write when `DryRun` is true (mechanism: `if DryRun { continue;
//!   }` and `if !DryRun`).
//! - Counts a repository whose target remote already holds the canonical URL
//!   and has no `origin` as clean and never touches it (mechanism: `Canonical
//!   && !HasOrigin`).
//! - Refuses to invent a `Parent`: it reports an existing one, or adds one only
//!   from cached `Parent.Owner`/`Parent.Name` (mechanism: `match Cached`).
//!
//! ## Limits
//!
//! - Does not report a repository whose handle cannot be opened; it is skipped
//!   (mechanism: `continue` on `Handle::Fn` error).
//! - Does not skip a repository with no `Source` or `origin`; it reports it and
//!   continues.
//! - Does not guarantee `Adopt` succeeds; it warns `"pushDefault not written"`.
//!
//! Because: a vendored upstream (`rollup/rollup`, `tc39/test262`) is not ours,
//! so the owner decides whether the remote is named `Source` or `Parent`.

pub mod Adopt;

pub mod Held;

pub mod Owns;

/// Rewrite every repository's fork remote into the canonical `Source`.
///
/// # Errors
///
/// Returns an error from `Scope::Fn`, or `Enum::Git` when deleting `origin`,
/// setting a remote URL, or adding `Parent` fails.
pub fn Fn(Root: &Path, Whole: bool, DryRun: bool) -> ErrorResultType<()> {
	let Tree = crate::Read::Locate::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Repository, &["configure", "remotes"]);

	let mut Written = 0usize;

	let mut Clean = 0usize;

	let mut Missing = 0usize;

	let mut Parents = 0usize;

	for Target in &Tree {
		let Handle = M!(Take_Ok_Or(
			crate::Read::Locate::Handle::Fn(Target),
			Found,
			_,
			continue
		));

		if Handle.find_remote("Parent").is_ok() {
			Parents += 1;
		}

		let Held = Held::Fn(&Handle);

		let URL = M!(Let_Some(Held, URL, {
			Missing += 1;

			Report::Detail(Word::Skip, &[&Target.Name, "no Source or origin"]);

			continue;
		}));

		let Wanted = M!(Take_Some_Or(
			crate::RemoteAccess::Access::URL::Normalise::Fn(&URL),
			Found,
			URL.trim().to_string()
		));

		// `Source` is our fork, `Parent` is somebody else's repository. The
		// script this ports renamed `origin` to `Source` unconditionally,
		// which mislabels a vendored upstream (`rollup/rollup`,
		// `tc39/test262`) as ours - so the owner decides the name.
		let Name = match Owns::Fn(&Wanted) {
			true => "Source",

			false => "Parent",
		};

		let Canonical = Handle
			.find_remote(Name)
			.ok()
			.and_then(|Each| Each.url().ok().map(|Each| Each == Wanted))
			.unwrap_or(false);

		let HasOrigin = Handle.find_remote("origin").is_ok();

		if Canonical && !HasOrigin {
			Clean += 1;

			continue;
		}

		Written += 1;

		Report::Detail(
			Word::Write,
			&[
				&Target.Name,
				&Wanted,
				&format!(
					"{}{}",
					Name,
					match (HasOrigin, DryRun) {
						(true, true) => " would drop origin",

						(true, false) => " dropped origin",

						(false, true) => " would set",

						(false, false) => " set",
					}
				),
			],
		);

		if DryRun {
			continue;
		}

		if HasOrigin {
			Handle.remote_delete("origin").map_err(|Cause| {
				RuntimeErrorEnum::Git(format!(
					"delete origin {}: {}",
					Target.Name, Cause
				))
			})?;
		}

		match Handle.find_remote(Name) {
			Ok(_) => {
				Handle.remote_set_url(Name, &Wanted).map_err(|Cause| {
					RuntimeErrorEnum::Git(format!(
						"set-url {}: {}",
						Target.Name, Cause
					))
				})?;
			},

			Err(_) => {
				Handle.remote(Name, &Wanted).map_err(|Cause| {
					RuntimeErrorEnum::Git(format!(
						"add {} {}: {}",
						Name, Target.Name, Cause
					))
				})?;
			},
		}

		// A branch with no upstream in a repository that holds two remotes has
		// no push destination at all: `git push` refuses rather than guessing.
		// Measured on this tree, that refusal is `No configured push
		// destination` in the twelve repositories carrying `Parent` and
		// `Source`, so the fork is named as the default here.
		if Name == "Source" && !Adopt::Fn(&Handle) {
			Report::Warn(
				&Target.Path.display().to_string(),
				Word::Write,
				"pushDefault not written",
			);
		}

		// The shell assembled `Parent` from its cached `$OwnerParent` /
		// `$NameParent` pair, which `Repository Identity` now caches as
		// `Parent.Owner` and `Parent.Name`. A fork with no `Parent` remote can
		// therefore be given one instead of being reported as unparented.
		if Handle.find_remote("Parent").is_err() {
			match Handle.config().ok().and_then(|Each| {
				Some(format!(
					"ssh://git@github.com/{}/{}.git",
					Each.get_string("Parent.Owner").ok()?,
					Each.get_string("Parent.Name").ok()?
				))
			}) {
				Some(URL) => {
					Report::Detail(
						Word::Upstream,
						&[
							&Target.Name,
							&URL,
							::Runtime::Report::Phase::Fn(
								DryRun,
								"would add Parent",
								"added Parent",
							),
						],
					);

					if !DryRun {
						Handle.remote("Parent", &URL).map_err(|Cause| {
							RuntimeErrorEnum::Git(format!(
								"add Parent {}: {}",
								Target.Name, Cause
							))
						})?;
					}
				},

				None => {},
			}
		}
	}

	Report::Detail(
		Word::Done,
		&[
			&Written.to_string(),
			::Runtime::Report::Phase::Fn(DryRun, "to configure", "configured"),
			&Clean.to_string(),
			"already",
			&Missing.to_string(),
			"without a remote",
			&Parents.to_string(),
			"with a Parent",
		],
	);

	Ok(())
}

use std::path::Path;

use Evidential::Record::Word::Enum::RecordWord as Word;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Report;
