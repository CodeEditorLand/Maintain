//! # Repository::Read::State::Identity: the owner and name of each remote, cached
//!
//! ## Contract
//!
//! - `Fn(Root: &Path, Whole: bool, DryRun: bool) -> Type<()>`: cache
//!   `Source.Owner`, `Source.Name`, `Parent.Owner` and `Parent.Name` in each
//!   repository's git config, derived from its remote URLs.
//! - `Split::Fn(URL: &str) -> Option<(String, String)>`: split a normalised
//!   GitHub URL into owner and repository name.
//! - `MUST NOT` rewrite a config key that already holds the same value
//!   (mechanism: `match` on `Held.as_deref() == Some(Value.as_str())`).
//! - `MUST NOT` write config when `DryRun` is true (mechanism: `match DryRun`).
//! - Refuses a remote that is not a GitHub URL by warning and skipping its keys
//!   (mechanism: `Option` from `Split::Fn` matched by `Let_Some`).
//! - Refuses a config write failure as `Enum::Git` (mechanism: `Result` via
//!   `map_err` and `?`).
//!
//! ## Limits
//!
//! - Does not ask GitHub for identity; only existing remote URLs are read.
//! - Does not report an absent `Parent` remote as unresolved; only a missing
//!   `Source` URL increments `Unknown`.
//! - Does not stop on a repository whose handle cannot be opened; that
//!   repository is skipped silently.
//!
//! Cohesive mechanism: `Fn` and `Split::Fn` share the GitHub identity
//! derivation; `Split::Fn` is called only by `Fn`.

pub mod Split {
	//! # Repository::Read::State::Identity::Split: a GitHub URL into owner and name
	//!
	//! ## Contract
	//!
	//! - `Fn(URL: &str) -> Option<(String, String)>`: normalise `URL` with
	//!   `Repository::RemoteAccess::Access::URL::Normalise` and return the
	//!   owner and repository name.
	//! - `MUST` require the `ssh://git@github.com/` prefix and non-empty owner
	//!   and name (mechanism: `strip_prefix`, `split_once` and `Option`
	//!   returns).
	//!
	//! ## Limits
	//!
	//! - Returns `None` for any URL that does not normalise to the SSH GitHub
	//!   form.

	/// Split a GitHub URL into its owner and repository name, or `None` when
	/// it is not a GitHub URL.
	pub fn Fn(URL:&str) -> Option<(String, String)> {
		let Normal =
			crate::Repository::RemoteAccess::Access::URL::Normalise::Fn(URL)?;

		let Body = Normal.strip_prefix("ssh://git@github.com/")?;

		let (Owner, Name) = Body.trim_end_matches(".git").split_once('/')?;

		if Owner.is_empty() || Name.is_empty() {
			return None;
		}

		Some((Owner.to_string(), Name.to_string()))
	}
}

/// Cache the owner and name of every remote of the tree.
///
/// # Errors
///
/// Returns an error when the repository scope cannot be resolved or when a
/// config value cannot be written.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {

	let Tree = crate::Repository::Read::Locate::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Repository, &["identity", "cache"]);

	let mut Written = 0usize;

	let mut Clean = 0usize;

	let mut Unknown = 0usize;

	for Target in &Tree {
		let Handle = M!(Take_Ok_Or(
			crate::Repository::Read::Locate::Handle::Fn(Target),

			Found,

			_,

			continue
		));

		let mut Mut = M!(Take_Ok(Handle.config(), Found, Cause, {
			Unknown += 1;

			Report::Warn(
				&Target.Path.display().to_string(),

				Word::Repository,

				&format!("config: {}", Cause),
			);

			continue;
		}));

		for (Remote, Prefix) in [("Source", "Source"), ("Parent", "Parent")] {
			let URL = crate::Repository::RemoteAccess::Access::Remote::URL::Fn(
				&Handle, Remote,
			);

			let URL = M!(Let_Some(URL, URL, {
				if Remote == "Source" {
					Unknown += 1;
				}

				continue;
			}));

			let (Owner, Name) = M!(Let_Some(Split::Fn(&URL), (Owner, Name), {
				Unknown += 1;

				Report::Warn(
					&Target.Path.display().to_string(),

					Word::Repository,

					&format!("{} is not a GitHub URL: {}", Remote, URL),
				);

				continue;
			}));

			[
				(format!("{}.Owner", Prefix), Owner),

				(format!("{}.Name", Prefix), Name),
			]
			.into_iter()
			.try_for_each(|(Key, Value)| {
				match Mut.get_string(&Key).ok().as_deref()

					== Some(Value.as_str())

				{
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

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report,
};
