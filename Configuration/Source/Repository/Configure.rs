//! # Repository::Configure: the `Source` remote, spelled one way
//!
//! ## What this is
//!
//! The `Configure` operation: every repository's fork remote resolved,
//! normalised to `ssh://git@github.com/<owner>/<repo>.git`, and registered as
//! `Source` - with a stray `origin` removed, since `origin` is not a name this
//! tree uses - and the publishing defaults pointed at it: `remote.pushDefault`
//! plus a `Current` and an `Integration` branch that track the fork.
//!
//! ## Why it exists
//!
//! Port of `Maintain/Fn/Configure/Remote.sh`. The script resolved the fork URL
//! from `Source` or `origin`, rewrote the scp-style `git@github.com:` spelling
//! into the `ssh://` one, deleted `origin`, and re-added `Source`. Doing it in
//! the crate means the same normalisation runs over the whole tree from one
//! verb, and a repository that is already correct is reported rather than
//! rewritten.
//!
//! ## What it refuses
//!
//! - An invented upstream: `Parent` is a fact about a fork's parent, and this
//!   verb does not guess it. A `Parent` that exists is reported, one that does
//!   not is reported as absent - the mapping that would supply it is a cache
//!   this crate does not have yet.
//! - A repository with neither remote: reported and skipped, because there is
//!   nothing to resolve a fork URL from.
//! - A write on `--DryRun`: the plan is printed and nothing changes.
//! - A silent rewrite: a repository whose `Source` already holds the canonical
//!   URL and which has no `origin` is counted as clean and never touched.
//!
//! Schema index: `Configure` declares the operation and its three relations.

use std::path::Path;

use ::Report::Word;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report,
};

pub mod Adopt;

pub mod Held;

pub mod Owns;

/// Rewrite every repository's fork remote into the canonical `Source`.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Repository, &["configure", "remotes"]);

	let mut Written = 0usize;

	let mut Clean = 0usize;

	let mut Missing = 0usize;

	let mut Parents = 0usize;

	for Target in &Tree {
		let Handle = match crate::Repository::Handle::Fn(Target) {
			Ok(Found) => Found,

			Err(_) => continue,
		};

		if Handle.find_remote("Parent").is_ok() {
			Parents += 1;
		}

		let Held = Held::Fn(&Handle);

		let Some(URL) = Held else {
			Missing += 1;

			Report::Detail(Word::Skip, &[&Target.Name, "no Source or origin"]);

			continue;
		};

		let Wanted = match crate::Repository::URL::Normalise::Fn(&URL) {
			Some(Found) => Found,

			None => URL.trim().to_string(),
		};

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
				Enum::Git(format!("delete origin {}: {}", Target.Name, Cause))
			})?;
		}

		match Handle.find_remote(Name) {
			Ok(_) => {
				Handle.remote_set_url(Name, &Wanted).map_err(|Cause| {
					Enum::Git(format!("set-url {}: {}", Target.Name, Cause))
				})?;
			},

			Err(_) => {
				Handle.remote(Name, &Wanted).map_err(|Cause| {
					Enum::Git(format!(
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
			let Cached = Handle.config().ok().and_then(|Each| {
				let Owner = Each.get_string("Parent.Owner").ok()?;

				let Name = Each.get_string("Parent.Name").ok()?;

				Some(format!("ssh://git@github.com/{}/{}.git", Owner, Name))
			});

			match Cached {
				Some(URL) => {
					Report::Detail(
						Word::Upstream,
						&[
							&Target.Name,
							&URL,
							crate::Runtime::Report::Phase::Fn(
								DryRun,
								"would add Parent",
								"added Parent",
							),
						],
					);

					if !DryRun {
						Handle.remote("Parent", &URL).map_err(|Cause| {
							Enum::Git(format!(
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
			crate::Runtime::Report::Phase::Fn(
				DryRun,
				"to configure",
				"configured",
			),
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
