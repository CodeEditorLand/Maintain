//! # Repository::Transport: every GitHub remote on the `ssh://` spelling
//!
//! ## What this is
//!
//! The `Transport` operation: every remote of every repository read, and each
//! GitHub URL normalised to the `ssh://git@github.com/...` spelling this tree
//! uses.
//!
//! ## Why it exists
//!
//! A clone taken over HTTPS keeps that URL in the repository configuration, so
//! a later fetch authenticates over HTTPS and asks for a credential the agent
//! cannot supply. The rewrite touches only the transport spelling of a URL:
//! the repository content, its refs and every other configuration key stay as
//! they are.
//!
//! ## What it refuses
//!
//! - A non-GitHub URL: left alone and counted, because another host may spell
//!   its ssh user and path differently.
//! - A remote that already holds the `ssh://` spelling: counted as clean and
//!   not rewritten.
//! - A write on `--DryRun`: the planned rewrites are printed and configuration
//!   is untouched.
//!
//! An anonymous promisor remote, which a partial clone records by URL, has no
//! `url` key and is therefore renamed rather than rewritten: the section name
//! is the URL, so moving the section moves the URL and keeps the `promisor`
//! and `partialclonefilter` keys.
//!
//! Schema index: `Transport` declares the operation and its one relation.

use crate::Runtime::Error::{Enum, Result::Type};

pub mod Promisor {

	//! # Repository::Transport::Promisor: the anonymous promisor remotes
	//!
	//! ## What this is
	//!
	//! The remote names a partial clone records by URL: a configuration section
	//! whose name is the URL and whose keys are `promisor` and
	//! `partialclonefilter`, with no `url` key for libgit2 to list.
	//!
	//! ## Why it exists
	//!
	//! `git remote -v` never shows such a remote, and libgit2's remote list
	//! cannot either, so a transport pass that only walked the listed remotes
	//! would leave one HTTPS URL behind. Reading the local configuration
	//! directly is the only way to see it.
	//!
	//! ## What it refuses
	//!
	//! - A non-local entry: only the repository's own configuration is renamed,
	//!   so a global promisor is not touched.
	//! - A duplicate name: the result is a `BTreeSet`, so one section is one
	//!   entry.
	//!
	//! Implementation detail: `Fn` is the only function here.

	use std::collections::BTreeSet;

	use crate::Runtime::Error::{Enum, Result::Type};

	/// The anonymous promisor remotes a partial clone records by URL.
	pub fn Fn(Handle:&git2::Repository) -> Type<Vec<String>> {
		let Settings = Handle
			.config()
			.map_err(|Cause| Enum::Git(format!("config: {}", Cause)))?;

		let mut Entries = Settings
			.entries(None)
			.map_err(|Cause| Enum::Git(format!("entries: {}", Cause)))?;

		let mut Found:BTreeSet<String> = BTreeSet::new();

		while let Some(Each) = Entries.next() {
			let Entry = match Each {
				Ok(Found) => Found,

				Err(_) => continue,
			};

			if Entry.level() != git2::ConfigLevel::Local {
				continue;
			}

			let Name = match Entry.name() {
				Ok(Found) => Found,

				Err(_) => continue,
			};

			let Some(Remote) = Name
				.strip_prefix("remote.")
				.and_then(|Each| Each.strip_suffix(".promisor"))
			else {
				continue;
			};

			Found.insert(Remote.to_string());
		}

		Ok(Found.into_iter().collect())
	}
}

/// Rewrite every GitHub HTTPS URL of `Target`'s remotes onto `ssh://`.
pub fn Fn(Target:&crate::Repository::Struct, DryRun:bool) -> Type<String> {
	let Handle = crate::Repository::Handle::Fn(Target)?;

	let Declared = Handle.remotes().map_err(|Cause| {
		Enum::Git(format!("remotes {}: {}", Target.Path.display(), Cause))
	})?;

	let Names:Vec<String> = Declared
		.iter()
		.filter_map(|Each| Each.ok().flatten())
		.map(|Name| Name.to_string())
		.collect();

	let Promisors = Promisor::Fn(&Handle)?;

	if Names.is_empty() && Promisors.is_empty() {
		return Ok("no remotes, left alone".to_string());
	}

	let Count = Names.len() + Promisors.len();

	let mut Changes:Vec<String> = Vec::new();

	let mut Clean = 0usize;

	let mut Other = 0usize;

	for Name in Names {
		let Remote = match Handle.find_remote(&Name) {
			Ok(Found) => Found,

			Err(Cause) => {
				Changes.push(format!("{}: {}", Name, Cause));

				continue;
			},
		};

		let URL = Remote.url().ok().map(|Each| Each.to_string());

		let Push = Remote.pushurl().ok().flatten().map(|Each| Each.to_string());

		match URL {
			Some(URL) => {
				match crate::Repository::URL::Normalise::Fn(&URL) {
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
											Enum::Git(format!(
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
				match crate::Repository::URL::Normalise::Fn(&Push) {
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
											Enum::Git(format!(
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
		let Wanted = match crate::Repository::URL::Normalise::Fn(&Name) {
			Some(Found) => Found,

			None => {
				Other += 1;

				continue;
			},
		};

		if Wanted == Name {
			Clean += 1;

			continue;
		}

		Changes.push(format!("{} (promisor) -> {}", Name, Wanted));

		if DryRun {
			continue;
		}

		let Done = crate::Runtime::Command::Run::Fn(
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
			Changes
				.push(crate::Repository::Outcome::Fn("rename-section", &Done));
		}
	}

	let Summary = format!(
		"{} remotes, {} {}, {} already ssh, {} other",
		Count,
		Changes.len(),
		crate::Runtime::Report::Phase::Fn(DryRun, "to rewrite", "rewritten"),
		Clean,
		Other
	);

	match Changes.is_empty() {
		true => Ok(Summary),

		false => Ok(format!("{}; {}", Changes.join("; "), Summary)),
	}
}
