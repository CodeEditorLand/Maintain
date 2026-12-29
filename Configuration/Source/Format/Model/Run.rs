//! # Format::Model::Run: the `Format` verb, one pass over the whole tree
//!
//! ## Contract
//!
//! - `Fn(&Path, Option<Vec<Kind::Enum>>, bool) -> Type<()>`: walk the tree,
//!   filter targets, run the native passes and then the four external programs,
//!   and render the report.
//! - `MUST` filter the finished walk once rather than re-walk for `--Only`
//!   (mechanism: `Tree::Fn` then `Filter::Fn`).
//! - `MUST` run the line-ending pass before every other native pass (mechanism:
//!   `Native::Fn` splits `Dos2Unix` targets first).
//! - `MUST NOT` run a native or external pass or write anything when `DryRun`
//!   is true (mechanism: `match DryRun` returns from the `true` arm after
//!   `Show::Fn`).
//! - Refuses a native or external failure that is not reported: the report is
//!   rendered and the error returned (mechanism: `M!` and `match External`
//!   returning `Err`).
//!
//! ## Limits
//!
//! - Does not resolve `LandRoot`; the caller supplies one root for every pass.
//! - Does not abort on a program's non-zero exit code; each program pass prints
//!   stderr and continues.
//! - Does not record external program work in `Report.Outcomes`; only native
//!   passes produce outcomes.
//!
//! Because: the order is the ported one; a program that reads a file with a
//! carriage return may write it back, so line endings are normalised first,
//! blank lines and Markdown tables follow, and the four programs run last.
//!
//! Implementation detail: `Filter::Fn`, `Native::Fn`, `External::Fn`,
//! `Merge::Fn` and `Collect::Fn` are private helpers of `Fn`; `Merge::Fn` is
//! called by `Native::Fn` alone.

mod Filter;

mod Native;

mod External;

mod Merge;

mod Collect;

/// Format one tree, or print what a run would cover.
///
/// # Errors
///
/// Returns `Err` when the walk or a native or external pass fails.
pub fn Fn(
	LandRoot:&Path,

	Only:Option<Vec<Kind::Enum>>,

	DryRun:bool,
) -> Type<()> {
	let mut Targets = Tree::Fn(LandRoot)?;

	crate::Format::Model::Run::Filter::Fn(&mut Targets, Only.as_deref());

	let mut Report = Report::Struct { Outcomes:Vec::new(), Targets };

	match DryRun {
		true => {
			Show::Fn(&Report, true);

			Ok(())
		},

		false => {
			let Outcomes = M!(Take_Ok(
				crate::Format::Model::Run::Native::Fn(&Report.Targets),
				Outcomes,
				Error,
				{
					Show::Fn(&Report, true);

					return Err(Error);
				}
			));

			Report.Outcomes = Outcomes;

			match crate::Format::Model::Run::External::Fn(
				LandRoot,
				&Report.Targets,
			) {
				Ok(()) => {},

				Err(Error) => {
					Show::Fn(&Report, true);

					return Err(Error);
				},
			}

			Show::Fn(&Report, false);

			Ok(())
		},
	}
}

use std::path::{Path, PathBuf};

use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Format::{
		Context::Tree,
		Kind,
		Model::{Report, Show},
		Outcome,
		Program::{Python, Rust, Shell, TypeScript},
		Rule::{Blank, Keys, LineEnding, Markdown},
		Target,
	},
};
use ::Runtime::Pool;
