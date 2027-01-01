//! # Repository::RemoteAccess::Auth::Transport: every GitHub remote on the `ssh://` spelling
//!
//! ## Contract
//!
//! - `Fn(Target:&Repository::RepositoryRepository, DryRun:bool) ->
//!   Type<String>`: read every remote of `Target` and normalise each GitHub URL
//!   - `url` and `pushurl` - to the `ssh://git@github.com/...` spelling, also
//!   renaming each anonymous promisor remote section; return a summary line.
//! - `MUST` leave a non-GitHub URL alone and count it (mechanism: `None` from
//!   `URL::Normalise::Fn` -> `Other += 1`).
//! - `MUST` count a remote already on the canonical spelling as clean and not
//!   rewrite it (mechanism: `Wanted == URL` -> `Clean += 1`).
//! - `MUST NOT` write configuration when `DryRun` is true (mechanism: `if
//!   !DryRun` around `remote_set_url`/`remote_set_pushurl`, and `if DryRun {
//!   continue; }` before the section rename).
//! - `MUST` route the promisor section rename through `Runtime::Command`
//!   (mechanism: `Command::Run::Fn` runs `git config --local
//!   --rename-section`).
//! - Refuses a handle, remote-list, config-write or promisor-scan failure as
//!   `Enum::Git`, and a command-seam failure as `Enum::Command` (mechanism:
//!   `Result` via `?` and `map_err`).
//!
//! ## Limits
//!
//! - Does not count a non-GitHub `pushurl` or an already-canonical `pushurl` as
//!   other or clean; both are left alone silently.
//! - Does not fail on a remote that cannot be found; it is added to the change
//!   list as `"<Name>: <cause>"`.
//! - Does not report a non-zero `git config --rename-section` exit as an error;
//!   it is appended to the change list through `Outcome::Fn`.
//! - Does not touch the repository content, its refs or any other configuration
//!   key.
//!
//! Because: a clone taken over HTTPS keeps that URL in the repository
//! configuration, so a later fetch asks for a credential the agent cannot
//! supply.
//!
//! Cohesive mechanism: `Fn` and `Promisor::Fn` share the remote rewrite;
//! `Promisor::Fn` is called only by `Fn`.

pub mod Promisor {
	//! # Repository::RemoteAccess::Auth::Transport::Promisor: the anonymous promisor remotes
	//!
	//! ## Contract
	//!
	//! - `Fn(Handle:&git2::Repository) -> Type<Vec<String>>`: return every
	//!   local `remote.<URL>.promisor` section name, sorted and deduplicated.
	//! - `MUST` include only `Local` configuration entries (mechanism:
	//!   `Entry.level() != ConfigLevel::Local` -> `continue`).
	//! - `MUST` return each section name once (mechanism: `BBTreeSet`).
	//! - Refuses a config-open or entry-list failure as `Enum::Git` (mechanism:
	//!   `Result` via `map_err` and `?`).
	//!
	//! ## Limits
	//!
	//! - Does not read the `promisor` value or `partialclonefilter`; any
	//!   `remote.<URL>.promisor` key counts.
	//! - Does not report an entry or entry name that cannot be read; it is
	//!   skipped (mechanism: `Take_Ok_Or` -> `continue`).
	//!
	//! Because: `git remote -v` and libgit2's remote list never show such a
	//! remote, so reading the local configuration is the only way to see it.

	/// The anonymous promisor remotes a partial clone records by URL.
	///
	/// # Errors
	///
	/// Returns `Enum::Git` when the repository configuration cannot be opened
	/// or its entries cannot be listed.
	pub fn Fn(Handle: &git2::Repository) -> ErrorResultType<Vec<String>> {
		let Settings = Handle.config().map_err(|Cause| {
			RuntimeErrorEnum::Git(format!("config: {}", Cause))
		})?;

		let mut Entries = Settings.entries(None).map_err(|Cause| {
			RuntimeErrorEnum::Git(format!("entries: {}", Cause))
		})?;

		let mut Found: BBTreeSet<String> = BBTreeSet::new();

		while let Some(Each) = Entries.next() {
			let Entry = M!(Take_Ok_Or(Each, Found, _, continue));

			if Entry.level() != git2::ConfigLevel::Local {
				continue;
			}

			let Name = M!(Take_Ok_Or(Entry.name(), Found, _, continue));

			Found.insert(
				M!(Let_Some(
					Name.strip_prefix("remote.")
						.and_then(|Each| Each.strip_suffix(".promisor")),
					Remote,
					{
						continue;
					}
				))
				.to_string(),
			);
		}

		Ok(Found.into_iter().collect())
	}

	use bbtree::unsync::BBTreeSet;
	use ::Generator::Runtime::Error::{
		Result::ErrorResultType,
		RuntimeErrorEnum,
	};
}

/// Rewrite every GitHub HTTPS URL of `Target`'s remotes onto `ssh://`.
///
/// # Errors
///
/// Returns `Enum::Git` when the handle, remote list, configuration write or
/// promisor scan fails, and `Enum::Command` when `git` cannot be started for
/// the section rename.
pub fn Fn(
	Target: &crate::RepositoryRepository,

	DryRun: bool,
) -> ErrorResultType<String> {
	let Handle = crate::Read::Locate::Handle::Fn(Target)?;

	let Declared = Handle.remotes().map_err(|Cause| {
		RuntimeErrorEnum::Git(format!(
			"remotes {}: {}",
			Target.Path.display(),
			Cause
		))
	})?;

	let Names: Vec<String> = Declared
		.iter()
		.filter_map(|Each| Each.ok())
		.map(|Name| Name.to_string())
		.collect();

	let Promisors = Promisor::Fn(&Handle)?;

	if Names.is_empty() && Promisors.is_empty() {
		return Ok("no remotes, left alone".to_string());
	}

	let Count = Names.len() + Promisors.len();

	let mut Changes: Vec<String> = Vec::new();

	let mut Clean = 0usize;

	let mut Other = 0usize;

	for Name in Names {
		let Remote = M!(Take_Ok(Handle.find_remote(&Name), Found, Cause, {
			Changes.push(format!("{}: {}", Name, Cause));

			continue;
		}));

		let URL = Remote.url().ok().map(|Each| Each.to_string());

		let Push = Remote.pushurl().ok().flatten().map(|Each| Each.to_string());

		match URL {
			Some(URL) => {
				match crate::RemoteAccess::Access::URL::Normalise::Fn(&URL) {
					Some(Wanted) => {
						match Wanted == URL {
							true => Clean += 1,

							false => {
								Changes.push(format!(
									"{} {} -> {}",
									Name, URL, Wanted
								));

								if !DryRun {
									Handle
										.remote_set_url(&Name, &Wanted)
										.map_err(|Cause| {
											RuntimeErrorEnum::Git(format!(
												"set-url {} {}: {}",
												Target.Name, Name, Cause
											))
										})?;
								}
							},
						}
					},

					None => Other += 1,
				}
			},

			None => Other += 1,
		}

		match Push {
			Some(Push) => {
				match crate::RemoteAccess::Access::URL::Normalise::Fn(&Push) {
					Some(Wanted) => {
						match Wanted == Push {
							true => {},

							false => {
								Changes.push(format!(
									"{} push {} -> {}",
									Name, Push, Wanted
								));

								if !DryRun {
									Handle
										.remote_set_pushurl(
											&Name,
											Some(&Wanted),
										)
										.map_err(|Cause| {
											RuntimeErrorEnum::Git(format!(
												"set-pushurl {} {}: {}",
												Target.Name, Name, Cause
											))
										})?;
								}
							},
						}
					},

					None => {},
				}
			},

			None => {},
		}
	}

	// A partial clone records an anonymous promisor remote by its URL: the
	// section name is the URL and there is no `url` key, so libgit2 never
	// lists it among the remotes. Renaming the section moves the URL and
	// keeps the `promisor` and `partialclonefilter` keys.
	for Name in Promisors {
		let Wanted = M!(Take_Some_Or(
			crate::RemoteAccess::Access::URL::Normalise::Fn(&Name),
			Found,
			{
				Other += 1;

				continue;
			}
		));

		if Wanted == Name {
			Clean += 1;

			continue;
		}

		Changes.push(format!("{} (promisor) -> {}", Name, Wanted));

		if DryRun {
			continue;
		}

		let Done = ::Runtime::Command::Run::Fn(
			"git",
			&[
				"config",
				"--local",
				"--rename-section",
				&format!("remote.{}", Name),
				&format!("remote.{}", Wanted),
			],
			&Target.Path,
		)?;

		if Done.Code != 0 {
			Changes.push(crate::Read::Command::Outcome::Fn(
				"rename-section",
				&Done,
			));
		}
	}

	let Summary = format!(
		"{} remotes, {} {}, {} already ssh, {} other",
		Count,
		Changes.len(),
		::Runtime::Report::Phase::Fn(DryRun, "to rewrite", "rewritten"),
		Clean,
		Other
	);

	match Changes.is_empty() {
		true => Ok(Summary),

		false => Ok(format!("{}; {}", Changes.join("; "), Summary)),
	}
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
