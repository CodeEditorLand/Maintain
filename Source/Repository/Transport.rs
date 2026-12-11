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
//! Implementation detail: `Rewrite` and `IsSsh` are used by `Fn` alone.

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

	if Names.is_empty() {
		return Ok("no remotes, left alone".to_string());
	}

	let Count = Names.len();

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
