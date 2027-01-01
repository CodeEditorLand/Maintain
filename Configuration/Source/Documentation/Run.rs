//! # Documentation::Run: the `Documentation` verb
//!
//! ## What this is
//!
//! The dispatcher: one operation, the root, and the answer to whether this run
//! may write. It resolves the covered trees once, so `Render` and `Verify`
//! cannot disagree about which trees exist. `Verify` selects the incremental
//! cached verification by default and `Verify::Full::Fn` when `Full` is set
//! (the CLI `--Full`/`--Release` flags or a release/full caller).
//!
//! ## Why it exists
//!
//! Two operations ask two questions about the same set of trees. Putting the
//! resolution here means the scope is read once, and a new operation is one arm
//! the compiler insists on rather than a second entry point.
//!
//! ## What it refuses
//!
//! - Its own root: the caller resolves it, so every operation reads the same
//!   one.
//! - A private dry run: the flag reaches the operation that writes.
//! - A second dispatcher: `CLI::Run` calls this and invents nothing.

/// Run one documentation operation over the tree.
pub fn Fn(
	LandRoot: &Path,
	Operation: Verb::DocumentationVerb,
	Only: &[String],
	DryRun: bool,
	Full: bool,
) -> ErrorResultType<()> {
	let Targets = Scope::Resolve::Fn(LandRoot, Only)?;

	match Operation {
		Verb::DocumentationVerb::Render => {
			Render::Fn(LandRoot, &Targets, DryRun)
		},

		Verb::DocumentationVerb::Verify => {
			Verify_Selection(LandRoot, &Targets, Full)?;

			if Only.is_empty() {
				Verify_Cross(LandRoot)?;
			}

			Ok(())
		},
	}
}

/// Verify the covered trees, selecting full uncached verification when `Full`
/// is set. Callers that only need verification (Regenerate/Validate/release)
/// use this owner directly.
pub fn Verify(
	LandRoot: &Path,
	Only: &[String],
	Full: bool,
) -> ErrorResultType<()> {
	let Targets = Scope::Resolve::Fn(LandRoot, Only)?;

	Verify_Selection(LandRoot, &Targets, Full)?;

	if Only.is_empty() {
		Verify_Cross(LandRoot)?;
	}

	Ok(())
}

fn Verify_Cross(LandRoot: &Path) -> ErrorResultType<()> {
	let Cross = crate::Documentation::Publish::Cross::Fn(LandRoot)?;

	if Cross.Passed() {
		let VerifiedText = Cross.Verified.to_string();

		Report::Detail(
			Word::Pass,
			&["documentation", VerifiedText.as_str(), "publish verified"],
		);

		return Ok(());
	}

	for Each in &Cross.Failures {
		Report::Warn(&Each.Tree, Word::Fail, &Each.Cause);
	}

	let Details: Vec<String> = Cross
		.Failures
		.iter()
		.map(|Each| format!("{}: {}", Each.Tree, Each.Cause))
		.collect();

	Err(RuntimeErrorEnum::Refused(format!(
		"documentation: publish verification failed: {}",
		Details.join("; ")
	)))
}

fn Verify_Selection(
	LandRoot: &Path,
	Targets: &[DocumentationScope],
	Full: bool,
) -> ErrorResultType<()> {
	match Full {
		true => Verify::Full::Fn(LandRoot, Targets),

		false => Verify::Fn(LandRoot, Targets),
	}
}

use std::path::Path;

use Evidential::Record::Word::Enum::RecordWord as Word;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Report;
use ::DocumentationCore::{Scope, Scope::DocumentationScope, Verb};

use crate::Documentation::{Render, Verify};
