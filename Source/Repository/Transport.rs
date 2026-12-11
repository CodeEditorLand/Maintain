//! # Repository::Transport: every GitHub remote on the `ssh://` spelling
//!
//! ## What this is
//!
//! The `Transport` operation: every remote of every repository read, and each
//! `https://github.com/...` URL rewritten to the `ssh://git@github.com/...`
//! spelling this tree uses.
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
//! Implementation detail: `Rewrite`, `IsSsh` and `Promisors` are used by `Fn`
//! alone.

use std::collections::BTreeSet;

use crate::Runtime::Error::{Enum, Result::Type};

/// Rewrite every GitHub HTTPS URL of `Target`'s remotes onto `ssh://`.
pub fn Fn(Target:&crate::Repository::Struct, DryRun:bool) -> Type<String> {
	let Handle = git2::Repository::open(&Target.Path).map_err(|Cause| {
		Enum::Git(format!("open {}: {}", Target.Path.display(), Cause))
	})?;

	let Declared = Handle.remotes().map_err(|Cause| {
		Enum::Git(format!("remotes {}: {}", Target.Path.display(), Cause))
	})?;

	let Names:Vec<String> = Declared
		.iter()
		.filter_map(|Each| Each.ok().flatten())
		.map(|Name| Name.to_string())
		.collect();

	let Promisors = Promisors(&Handle)?;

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

		let Url = Remote.url().ok().map(|Each| Each.to_string());

		let Push = Remote
			.pushurl()
			.ok()
			.flatten()
			.map(|Each| Each.to_string());

		match Url {
			Some(Url) => match Rewrite(&Url) {
				Some(Wanted) => match Wanted == Url {
					true => Clean += 1,

					false => {
						Changes.push(format!(
							"{} {} -> {}",
							Name, Url, Wanted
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
				},

				None => match IsSsh(&Url) {
					true => Clean += 1,

					false => Other += 1,
				},
			},

			None => Other += 1,
		}

		match Push {
			Some(Push) => match Rewrite(&Push) {
				Some(Wanted) => match Wanted == Push {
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
				},

				None => {},
			},

			None => {},
		}
	}

	// A partial clone records an anonymous promisor remote by its URL: the
	// section name is the URL and there is no `url` key, so libgit2 never
	// lists it among the remotes. Renaming the section moves the URL and
	// keeps the `promisor` and `partialclonefilter` keys.
	for Name in Promisors {
		let Wanted = match Rewrite(&Name) {
			Some(Found) => Found,

			None => match IsSsh(&Name) {
				true => {
					Clean += 1;

					continue;
				},

				false => {
					Other += 1;

					continue;
				},
			},
		};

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
			Changes.push(crate::Repository::Outcome::Fn(
				"rename-section",
				&Done,
			));
		}
	}

	let Summary = format!(
		"{} remotes, {} {}, {} already ssh, {} other",
		Count,
		Changes.len(),
		match DryRun {
			true => "to rewrite",

			false => "rewritten",
		},
		Clean,
		Other
	);

	match Changes.is_empty() {
		true => Ok(Summary),

		false => Ok(format!("{}; {}", Changes.join("; "), Summary)),
	}
}

/// Rewrite one GitHub HTTPS URL into the canonical `ssh://` spelling.
fn Rewrite(Url:&str) -> Option<String> {
	let Body = Url.trim().strip_prefix("https://github.com/")?;

	let Body = Body.trim_end_matches('/');

	if Body.is_empty() {
		return None;
	}

	let Body = match Body.ends_with(".git") {
		true => Body.to_string(),

		false => format!("{}.git", Body),
	};

	Some(format!("ssh://git@github.com/{}", Body))
}

/// Whether a URL already names the GitHub ssh transport.
fn IsSsh(Url:&str) -> bool {
	let Trimmed = Url.trim();

	Trimmed.starts_with("ssh://git@github.com/") || Trimmed.starts_with("git@github.com:")
}

/// The anonymous promisor remotes a partial clone records by URL.
fn Promisors(Handle:&git2::Repository) -> Type<Vec<String>> {
	let Settings = Handle.config().map_err(|Cause| {
		Enum::Git(format!("config: {}", Cause))
	})?;

	let mut Entries = Settings.entries(None).map_err(|Cause| {
		Enum::Git(format!("entries: {}", Cause))
	})?;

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
