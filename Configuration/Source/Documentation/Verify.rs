//! # Documentation::Verify: whether a tree is current
//!
//! ## What this is
//!
//! Reads every covered tree's `doc/index.html`, asks whether it carries the
//! active rustdoc's version line, and compares `doc/_headers` against the
//! policy in force.
//!
//! ## Why it exists
//!
//! rustdoc stamps its version into every page, and a tree built by one nightly
//! and a tree built by another differ in more than a footer: the search index
//! changes shape. A set of trees that disagree about their renderer is a set
//! that cannot be published together, and nothing else in the tree notices.
//!
//! The policy has the same problem from the other side: it is edited as a file,
//! so an edit leaves every published tree carrying the previous text until the
//! next render. Presence alone would call that current, so the bytes are
//! compared, not the path.
//!
//! ## What it refuses
//!
//! - A build: this reads, so it never invokes cargo and never writes.
//! - A parsed version: the active line is matched as a substring, so an
//!   unparseable stamp is stale rather than assumed current.
//! - An absent toolchain: an empty `rustdoc --version` is a refusal, not a
//!   match against every page.
//! - A stale set: one tree built by another renderer, or carrying another
//!   policy, fails the run, so the verb is a gate rather than a report nobody
//!   reads.
//!
//! Implementation detail: `Check` is used by `Fn` alone.

use std::path::Path;

use ::Evidential::Word;

use crate::{
	Documentation::{Policy, Scope, Tree},
	Runtime::{
		Error::{Enum, Result::Type},
		Report,
	},
};

/// Report, per tree, whether it was built by the active rustdoc.
pub fn Fn(LandRoot:&Path, Targets:&[Scope::Struct]) -> Type<()> {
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

	let Wanted = match Policy::Fn(LandRoot) {
		Ok(Wanted) => Wanted,

		Err(Cause) => return Err(Enum::Refused(Cause)),
	};

	Report::Line(
		Word::Note,
		&["documentation", &format!("{} trees", Targets.len()), &Active],
	);

	let mut Current = 0usize;

	let mut Stale = 0usize;

	// Every tree is one file read and one comparison, and no tree depends on
	// another, so the checks run on the pool and are reported in plan order.
	let Checked =
		crate::Runtime::Pool::Fn(Targets, |Target:&Scope::Struct| {
			Ok::<Result<(), String>, crate::Runtime::Error::Enum>(Check(
				Target, &Active, &Wanted,
			))
		})?;

	for (Target, Each) in Targets.iter().zip(Checked) {
		match Each {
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

/// One tree: current renderer, and the policy in force.
fn Check(
	Target:&Scope::Struct,
	Active:&str,
	Wanted:&str,
) -> Result<(), String> {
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

	match std::fs::read_to_string(Doc.join("_headers")) {
		Ok(Written) if Written == Wanted => Ok(()),

		Ok(_) => Err("_headers: not the current policy".to_string()),

		Err(Cause) => Err(format!("_headers: {}", Cause)),
	}
}
