//! # Repository::Identity: the owner and name of each remote, cached
//!
//! ## What this is
//!
//! The `Identity` operation: for every repository, the owner and repository
//! name behind `Source` and behind `Parent`, written into git config as
//! `Source.Owner`, `Source.Name`, `Parent.Owner` and `Parent.Name`.
//!
//! ## Why it exists
//!
//! Port of the first half of `Maintain/Fn/Cache.sh`, which resolved those four
//! values per repository, cached them in git config, and then every other
//! script read them back - `Configure` assembled the `Parent` URL from
//! `$OwnerParent/$NameParent`, `Reset` from the same pair. The values are
//! derivable from the remotes themselves, so this verb reads the URLs the
//! repository already has instead of asking GitHub, and caches the same keys
//! the shell cached.
//!
//! ## What it refuses
//!
//! - A guessed identity: a remote that is not a GitHub URL is reported and
//!   skipped rather than split into nonsense.
//! - A repository with no `Parent`: only `Source.*` is cached, because a
//!   non-fork has no parent to name.
//! - A write on `--DryRun`: the keys and values are printed and config is
//!   untouched.
//! - A silent overwrite: a key that already holds the same value is counted and
//!   not rewritten.
//!
//! Schema index: `Identity` declares the operation and its one relation.

use std::path::Path;

use ::Report::Word;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report,
};

pub mod Split {

	//! # Repository::Identity::Split: a GitHub URL into owner and name
	//!
	//! ## What this is
	//!
	//! The `owner` and `repository` pair behind one remote URL, after the URL
	//! has been normalised.
	//!
	//! ## Why it exists
	//!
	//! `Identity` caches the pair in git config, and `Configure` later
	//! assembles a `Parent` URL from it. Composing `URL::Normalise` means the
	//! three GitHub spellings are parsed once, and a URL that is not GitHub is
	//! refused before it can become a nonsense pair.
	//!
	//! ## What it refuses
	//!
	//! - A non-GitHub URL: `None`, so the caller reports it instead of caching
	//!   a guess.
	//! - An empty owner or name: `None`, because a half pair is not an
	//!   identity.
	//!
	//! Implementation detail: `Fn` is the only function here.

	/// Split a GitHub URL into its owner and repository name.
	pub fn Fn(URL:&str) -> Option<(String, String)> {
		let Normal = crate::Repository::URL::Normalise::Fn(URL)?;

		let Body = Normal.strip_prefix("ssh://git@github.com/")?;

		let (Owner, Name) = Body.trim_end_matches(".git").split_once('/')?;

		if Owner.is_empty() || Name.is_empty() {
			return None;
		}

		Some((Owner.to_string(), Name.to_string()))
	}
}

/// Cache the owner and name of every remote of the tree.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Repository, &["identity", "cache"]);

	let mut Written = 0usize;

	let mut Clean = 0usize;

	let mut Unknown = 0usize;

	for Target in &Tree {
		let Handle = match crate::Repository::Handle::Fn(Target) {
			Ok(Found) => Found,

			Err(_) => continue,
		};

		let Mut = match Handle.config() {
			Ok(Found) => Found,

			Err(Cause) => {
				Unknown += 1;

				Report::Warn(
					&Target.Path.display().to_string(),
					Word::Repository,
					&format!("config: {}", Cause),
				);

				continue;
			},
		};

		let mut Mut = Mut;

		for (Remote, Prefix) in [("Source", "Source"), ("Parent", "Parent")] {
			let URL = crate::Repository::Remote::URL::Fn(&Handle, Remote);

			let Some(URL) = URL else {
				if Remote == "Source" {
					Unknown += 1;
				}

				continue;
			};

			let Some((Owner, Name)) = Split::Fn(&URL) else {
				Unknown += 1;

				Report::Warn(
					&Target.Path.display().to_string(),
					Word::Repository,
					&format!("{} is not a GitHub URL: {}", Remote, URL),
				);

				continue;
			};

			[
				(format!("{}.Owner", Prefix), Owner),
				(format!("{}.Name", Prefix), Name),
			]
			.into_iter()
			.try_for_each(|(Key, Value)| {
				let Held = Mut.get_string(&Key).ok();

				match Held.as_deref() == Some(Value.as_str()) {
					true => {
						Clean += 1;

						return Ok(());
					},

					false => {},
				}

				Written += 1;

				Report::Detail(
					Word::Write,
					&[
						&Target.Name,
						&Key,
						&Value,
						crate::Runtime::Report::Phase::Fn(
							DryRun,
							"would cache",
							"cached",
						),
					],
				);

				match DryRun {
					true => Ok(()),

					false => {
						Mut.set_str(&Key, &Value).map_err(|Cause| {
							Enum::Git(format!(
								"config {} {}: {}",
								Key, Target.Name, Cause
							))
						})
					},
				}
			})?;
		}
	}

	Report::Detail(
		Word::Done,
		&[
			&Written.to_string(),
			crate::Runtime::Report::Phase::Fn(DryRun, "to cache", "cached"),
			&Clean.to_string(),
			"already",
			&Unknown.to_string(),
			"unresolved",
		],
	);

	Ok(())
}
