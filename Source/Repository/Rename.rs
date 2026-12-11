//! # Repository::Rename: one spelling for the name of a fork
//!
//! ## What this is
//!
//! The `Rename` operation: every repository's GitHub name rewritten in the
//! house spelling - each hyphen-separated segment capitalised, then the word
//! `vscode` replaced by `Land` - and pushed to GitHub with `gh repo rename`.
//!
//! ## Why it exists
//!
//! Port of `Maintain/Rename/Dependency.sh`, whose `awk` capitalised each
//! `-`-separated word and whose `sed` mapped `vscode` to `Land`, so
//! `vscode-swc-devtools` became `LandSwcDevtools`. A fork that keeps its
//! parent's name is indistinguishable from the parent in a list, and the tree
//! already spells its own repositories this way.
//!
//! ## What it refuses
//!
//! - A rename on `--DryRun`: the old and new names are printed and nothing is
//!   sent, because a rename changes every URL that points at the repository.
//! - A repository already spelled right: counted and never touched.
//! - A guessed slug: it comes from the `Source` remote, and a repository
//!   without one is reported and skipped.
//! - A silent failure: a rename that GitHub rejects is reported with its
//!   repository and does not stop the next one.
//!
//! Implementation detail: `Wanted`, `Slug` and `API` are used by `Fn` alone.

use std::path::Path;

use crate::Runtime::{
	Command,
	Error::{Enum, Result::Type},
	Report::{self, Word},
};

/// Rename every repository of the tree into the house spelling.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Repository, &["rename"]);

	let mut Renamed = 0usize;

	let mut Already = 0usize;

	let mut Failed = 0usize;

	let mut Skipped = 0usize;

	for Target in &Tree {
		let Handle = match git2::Repository::open(&Target.Path) {
			Ok(Found) => Found,

			Err(_) => continue,
		};

		let Some(Slug) = Slug(&Handle) else {
			Skipped += 1;

			continue;
		};

		let (Owner, Name) = match Slug.split_once('/') {
			Some(Found) => Found,

			None => {
				Skipped += 1;

				continue;
			},
		};

		let Wanted = Wanted(Name);

		if Wanted == Name {
			Already += 1;

			continue;
		}

		Renamed += 1;

		Report::Detail(
			Word::Write,
			&[
				&format!("{}/{}", Owner, Name),
				&Wanted,
				match DryRun {
					true => "would rename",

					false => "renamed",
				},
			],
		);

		if DryRun {
			continue;
		}

		let Args = [
			"repo".to_string(),
			"rename".to_string(),
			"--repo".to_string(),
			Slug.clone(),
			Wanted.clone(),
			"--yes".to_string(),
		];

		match API(&Args) {
			Ok(()) => {},

			Err(Cause) => {
				Failed += 1;

				Report::Warn(
					&Target.Path.display().to_string(),
					Word::Repository,
					&format!("{}: {}", Slug, Cause),
				);
			},
		}
	}

	Report::Detail(
		Word::Done,
		&[
			&Renamed.to_string(),
			match DryRun {
				true => "to rename",

				false => "renamed",
			},
			&Already.to_string(),
			"already",
			&Failed.to_string(),
			"failed",
			&Skipped.to_string(),
			"skipped",
		],
	);

	Ok(())
}

/// The house spelling: each `-` segment capitalised, `vscode` mapped to `Land`.
fn Wanted(Name:&str) -> String {
	let Joined:String = Name
		.split('-')
		.map(|Each| {
			let mut Chars = Each.chars();

			match Chars.next() {
				Some(First) => {
					format!("{}{}", First.to_uppercase(), Chars.as_str())
				},

				None => String::new(),
			}
		})
		.collect();

	// The shell's `sed -E 's/vscode/Land/gI'`: case-insensitive, global.
	let Lower = Joined.to_ascii_lowercase();

	let mut Out = String::with_capacity(Joined.len());

	let mut At = 0usize;

	while At < Joined.len() {
		if Lower[At..].starts_with("vscode") {
			Out.push_str("Land");

			At += 6;

			continue;
		}

		Out.push(Joined.as_bytes()[At] as char);

		At += 1;
	}

	Out
}

/// Run one `gh repo rename` through the crate's command seam.
fn API(Args:&[String]) -> Result<(), String> {
	let Borrowed:Vec<&str> = Args.iter().map(|Each| Each.as_str()).collect();

	let Done = Command::Run::Fn("gh", &Borrowed, Path::new("."))
		.map_err(|Cause| Cause.to_string())?;

	match Done.Code {
		0 => Ok(()),

		Code => Err(format!("exited {}", Code)),
	}
}

/// The `owner/name` slug the `Source` remote names.
fn Slug(Handle:&git2::Repository) -> Option<String> {
	let Url = Handle
		.find_remote("Source")
		.ok()
		.and_then(|Each| Each.url().ok().map(|Each| Each.to_string()))?;

	let Body = Url
		.trim()
		.strip_prefix("ssh://git@github.com/")
		.or_else(|| Url.trim().strip_prefix("https://github.com/"))
		.or_else(|| Url.trim().strip_prefix("git@github.com:"))?
		.trim_end_matches('/')
		.trim_end_matches(".git");

	Some(Body.to_string())
}
