//! # Repository::Gitlink::Declare::Module: one canonical spelling for every `.gitmodules`
//!
//! ## Contract
//!
//! - `Fn(Root: &Path, DryRun: bool) -> Type<()>`: rewrite every `.gitmodules`
//!   under `Root` in canonical shape, adding a section for each index gitlink
//!   the file does not declare.
//! - `MUST` shape vendored repositories' `.gitmodules` like any other
//!   (mechanism: `Walk` has no vendored exclusion).
//! - `MUST` preserve comment lines (`#`/`;`) and re-emit every key (mechanism:
//!   `Parse` collects and `Render` writes all keys).
//! - `MUST` ensure every section carries `ignore = all` (mechanism: `Render`
//!   adds it when absent).
//! - `MUST` order keys `path`, `url`, `ignore`, `branch`, then remaining keys
//!   alphabetically (mechanism: `Order` and the sort).
//! - `MUST NOT` write a file when `DryRun` is true (mechanism: `if DryRun`
//!   before `fs::write`).
//! - Refuses malformed `.gitmodules` (unterminated section, line outside a
//!   section, line without `=`) as `Enum::Manifest` (mechanism: `Result` from
//!   `Parse`).
//! - Refuses a missing section URL by warning and leaving the section out
//!   (mechanism: `Option` from `URL`).
//!
//! ## Limits
//!
//! - Does not walk deeper than 6 levels; it skips `Target`, `node_modules`,
//!   `.git` and `vendor`.
//! - Does not add a section when the directory cannot be opened as a repository
//!   or its index cannot be read; those cases return no additions silently.
//! - Does not preserve blank-line layout; comments are re-emitted before the
//!   section they attach to.
//! - Does not validate that existing section names match the index; only
//!   missing index gitlinks are added.
//!
//! Implementation detail: `Document`, `Section`, `Outcome`, `Walk`, `Parse`,
//! `Render`, `Order`, `Reconcile`, `URL` and `Branch` are used by `Fn` alone.

pub mod Format;

pub mod Link;

pub mod Model;

pub mod Traverse;

/// Rewrite every `.gitmodules` we own in the canonical shape.
///
/// # Errors
///
/// Returns `Enum::IO` when a file cannot be read or written, or
/// `Enum::Manifest` when a file cannot be parsed.
pub fn Fn(Root:&Path, DryRun:bool) -> Type<()> {
	let Tree =
		crate::Repository::Gitlink::Declare::Module::Traverse::Walk::Fn(Root);

	// Every file is its own read, parse, index reconcile and render, so the
	// pass runs on the pool; the reports and writes stay here, in tree order,
	// so a reader sees the same output as a sequential pass.
	let Outcomes = Pool::Ordered::Fn::Fn(
		&Tree,
		|Target:&PathBuf| -> Type<Model::Outcome::Struct> {
			let File = Target.join(".gitmodules");

			// Every `.gitmodules` in this tree is ours to shape: vendored
			// repositories declare the same sections and keys, so skipping them
			// would leave one tree in two formats.
			let Held = fs::read_to_string(&File).map_err(Enum::IO)?;

			let mut Document =
				crate::Repository::Gitlink::Declare::Module::Format::Parse::Fn(
					&Held,
				)?;

			let (Found, Warnings) = crate::Repository::Gitlink::Declare::Module::Link::Reconcile::Fn(Target, &mut Document)?;

			Ok(Model::Outcome::Struct {
				File,
				Found,
				Held,
				Rendered:Format::Render::Fn(&Document),
				Warnings,
			})
		},
	)?;

	let mut Written = 0usize;

	let mut Clean = 0usize;

	let mut Added = 0usize;

	for Outcome in Outcomes {
		let File = Outcome.File;

		for Warning in &Outcome.Warnings {
			Report::Warn(&File.display().to_string(), Word::Submodule, Warning);
		}

		for Each in &Outcome.Found {
			Report::Detail(
				Word::Write,
				&[
					&File.display().to_string(),
					crate::Runtime::Report::Phase::Fn(
						DryRun,
						"would add",
						"added",
					),
					Each,
				],
			);
		}

		Added += Outcome.Found.len();

		if Outcome.Rendered == Outcome.Held {
			Clean += 1;

			continue;
		}

		Written += 1;

		Report::Detail(
			Word::Write,
			&[
				&File.display().to_string(),
				crate::Runtime::Report::Phase::Fn(
					DryRun,
					"would normalise",
					"normalised",
				),
			],
		);

		if DryRun {
			continue;
		}

		Hosted::File::WriteChanged::Fn(&File, &Outcome.Rendered)
			.map_err(|Cause| Enum::IO(std::io::Error::other(Cause)))?;
	}

	Report::Detail(
		Word::Done,
		&[
			&Written.to_string(),
			crate::Runtime::Report::Phase::Fn(DryRun, "to write", "written"),
			&Clean.to_string(),
			"already",
			&Added.to_string(),
			"sections added",
		],
	);

	Ok(())
}

use std::{
	collections::VecDeque,
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeSet;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::{
	Pool,
	Report,
};
