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
//! Implementation detail: `Split`, `Pair` and `Cache` are used by `Fn` alone.

use std::path::Path;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report::{self, Word},
};

/// Cache the owner and name of every remote of the tree.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Repository, &["identity", "cache"]);

	let mut Written = 0usize;

	let mut Clean = 0usize;

	let mut Unknown = 0usize;

	for Target in &Tree {
		let Handle = match git2::Repository::open(&Target.Path) {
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
			let Url = Handle
				.find_remote(Remote)
				.ok()
				.and_then(|Each| Each.url().ok().map(|Each| Each.to_string()));

			let Some(Url) = Url else {
				if Remote == "Source" {
					Unknown += 1;
				}

				continue;
			};

			let Some((Owner, Name)) = Split(&Url) else {
				Unknown += 1;

				Report::Warn(
					&Target.Path.display().to_string(),
					Word::Repository,
					&format!("{} is not a GitHub URL: {}", Remote, Url),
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
						match DryRun {
							true => "would cache",

							false => "cached",
						},
					],
				);

				match DryRun {
					true => Ok(()),

					false => Mut.set_str(&Key, &Value).map_err(|Cause| {
						Enum::Git(format!(
							"config {} {}: {}",
							Key, Target.Name, Cause
						))
					}),
				}
			})?;
		}
	}

	Report::Detail(
		Word::Done,
		&[
			&Written.to_string(),
			match DryRun {
				true => "to cache",

				false => "cached",
			},
			&Clean.to_string(),
			"already",
			&Unknown.to_string(),
			"unresolved",
		],
	);

	Ok(())
}

/// Split a GitHub URL into its owner and repository name.
fn Split(Url:&str) -> Option<(String, String)> {
	let Body = Url
		.trim()
		.strip_prefix("ssh://git@github.com/")
		.or_else(|| Url.trim().strip_prefix("https://github.com/"))
		.or_else(|| Url.trim().strip_prefix("git@github.com:"))?;

	let Body = Body.trim_end_matches('/').trim_end_matches(".git");

	let (Owner, Name) = Body.split_once('/')?;

	if Owner.is_empty() || Name.is_empty() {
		return None;
	}

	Some((Owner.to_string(), Name.to_string()))
}
