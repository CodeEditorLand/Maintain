//! # Repository::Rename: one spelling for the name of a fork
//!
//! ## Contract
//!
//! - `Fn(Root: &Path, Whole: bool, DryRun: bool) -> Type<()>`: rename each
//!   repository whose GitHub name is not in house spelling by calling `gh repo
//!   rename --repo <Owner>/<Name> <Wanted> --yes`.
//! - `Wanted::Fn(Name: &str) -> String`: capitalise each `-`-separated segment,
//!   join without separators, and replace every case-insensitive `vscode` with
//!   `Land`.
//! - `MUST NOT` rename a repository already in house spelling (mechanism: `if
//!   Wanted == Name` early `continue`).
//! - `MUST NOT` send a rename when `DryRun` is true (mechanism: early
//!   `continue` before `GitHub::API::Fn`).
//! - Refuses a missing slug or malformed slug by counting it skipped
//!   (mechanism: `Option` checks).
//! - Refuses a `gh` rename failure by warning and counting it failed
//!   (mechanism: `match` on `GitHub::API::Fn`).
//!
//! ## Limits
//!
//! - Does not verify the new name is free on GitHub before attempting the
//!   rename.
//! - Does not rename a repository whose handle cannot be opened; it is skipped
//!   silently.
//! - Does not stop on a failed rename; the remaining repositories are still
//!   processed.
//!
//! Cohesive mechanism: `Fn` and `Wanted::Fn` share the rename contract;
//! `Wanted::Fn` is called only by `Fn`.

use std::path::Path;

use Evidential::Word;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report,
};

pub mod Wanted {
	//! # Repository::Rename::Wanted: the house spelling of a repository name
	//!
	//! ## Contract
	//!
	//! - `Fn(Name: &str) -> String`: capitalise each `-`-separated segment,
	//!   join without separators, and replace every case-insensitive `vscode`
	//!   with `Land`.
	//! - `MUST` treat an empty segment as empty output (mechanism: `match
	//!   Chars.next()`).
	//!
	//! ## Limits
	//!
	//! - Does not preserve hyphens or other separators.
	//! - Does not validate that the result is a legal GitHub repository name.

	/// The house spelling: each `-` segment capitalised, `vscode` mapped to
	/// `Land`.
	pub fn Fn(Name:&str) -> String {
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

		// Case-insensitive, global replacement of `vscode` with `Land`.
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
}

/// Rename every repository of the tree into the house spelling.
///
/// # Errors
///
/// Returns an error when the repository scope cannot be resolved.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Repository, &["rename"]);

	let mut Renamed = 0usize;

	let mut Already = 0usize;

	let mut Failed = 0usize;

	let mut Skipped = 0usize;

	for Target in &Tree {
		let Handle = M!(Take_Ok_Or(
			crate::Repository::Handle::Fn(Target),
			Found,
			_,
			continue
		));

		let Slug =
			M!(Let_Some(crate::Repository::URL::Slug::Fn(&Handle), Slug, {
				Skipped += 1;

				continue;
			}));

		let (Owner, Name) = M!(Take_Some_Or(Slug.split_once('/'), Found, {
			Skipped += 1;

			continue;
		}));

		let Wanted = Wanted::Fn(Name);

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
				crate::Runtime::Report::Phase::Fn(
					DryRun,
					"would rename",
					"renamed",
				),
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

		match crate::Repository::GitHub::API::Fn(&Args) {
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
			crate::Runtime::Report::Phase::Fn(DryRun, "to rename", "renamed"),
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
