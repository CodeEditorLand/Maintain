//! # Documentation::Verify: whether a tree was built by the active rustdoc
//!
//! ## What this is
//!
//! Reads every covered tree's `doc/index.html`, asks whether it carries the
//! active rustdoc's version line, and checks that the hand-maintained
//! `_headers` is still there.
//!
//! ## Why it exists
//!
//! rustdoc stamps its version into every page, and a tree built by one nightly
//! and a tree built by another differ in more than a footer: the search index
//! changes shape. A set of trees that disagree about their renderer is a set
//! that cannot be published together, and nothing else in the tree notices.
//!
//! ## What it refuses
//!
//! - A build: this reads, so it never invokes cargo and never writes.
//! - A parsed version: the active line is matched as a substring, so an
//!   unparseable stamp is stale rather than assumed current.
//! - An absent toolchain: an empty `rustdoc --version` is a refusal, not a
//!   match against every page.
//! - A stale set: one tree built by another renderer fails the run, so the verb
//!   is a gate rather than a report nobody reads.
//!
//! Implementation detail: `Check` is used by `Fn` alone.

use crate::{
	Documentation::{Scope, Tree},
	Runtime::{
		Error::{Enum, Result::Type},
		Report::{self, Word},
	},
};

/// Report, per tree, whether it was built by the active rustdoc.
pub fn Fn(Targets:&[Scope::Struct]) -> Type<()> {
	let Active =
		crate::Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	match Active.is_empty() {
		true => {
			return Err(Enum::Refused(
				"rustdoc: not on the search path".to_string(),
			));
		},

		false => {},
	}

	Report::Line(
		Word::Note,
		&["documentation", &format!("{} trees", Targets.len()), &Active],
	);

	let mut Current = 0usize;

	let mut Stale = 0usize;

	for Target in Targets {
		match Check(Target, &Active) {
			Ok(()) => {
				Report::Detail(Word::Pass, &[&Target.Name, "current"]);

				Current += 1;
			},

			Err(Cause) => {
				Report::Warn(&Target.Name, Word::Fail, &Cause);

				Stale += 1;
			},
		}
	}

	let CurrentText = Current.to_string();

	let StaleText = Stale.to_string();

	Report::Detail(Word::Done, &[&CurrentText, "current", &StaleText, "stale"]);

	match Stale {
		0 => Ok(()),

		Count => {
			Err(Enum::Refused(format!(
				"documentation: {} trees are not current",
				Count
			)))
		},
	}
}

/// One tree: current renderer, and the policy still present.
fn Check(Target:&Scope::Struct, Active:&str) -> Result<(), String> {
	let Doc = Target.Directory.join(Tree::Path).join("doc");

	let Index = Doc.join("index.html");

	let Page = match std::fs::read_to_string(&Index) {
		Ok(Page) => Page,

		Err(Cause) => return Err(format!("index.html: {}", Cause)),
	};

	match Page.contains(Active) {
		true => {},

		false => return Err("built by another rustdoc".to_string()),
	}

	match Doc.join("_headers").is_file() {
		true => Ok(()),

		false => Err("_headers: missing".to_string()),
	}
}
