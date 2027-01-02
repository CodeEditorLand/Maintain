//! # FeatureConformance::Gate: behavior-loss and conformance gate
//!
//! ## Contract
//!
//! - `Check(<LandRoot>) -> Result<(), String>`: derives the conformance matrix
//!   fresh through a plain read-only machine, verifies every structural
//!   invariant (including the accepted baseline and zero regressions), rejects
//!   every error-severity finding (unclassified omissions, declared-unavailable
//!   omissions, parity drops, fork drift, orphan Cargo features, missing hooks,
//!   requirement gaps), then hands one `Hosted::Derivation::Drift::Declaration::Struct`
//!   to the shared drift engine: the generated report and certificate, the
//!   owned output directory and the certificate check through
//!   `Hosted::Provenance::Emit` are verified in one place with the exact
//!   regeneration command. The shared
//!   `Provenance::Digest::Certificate::Resolve_Certificate_Row::Fn` resolver handles
//!   generator-owned certificate input rows.
//! - `Validate(<LandRoot>) -> Result<Matrix, String>`: derives and checks the
//!   invariants without comparing committed files.
//!
//! ## Limits
//!
//! - Reads only; never writes generated files or the baseline.
//! - Strategy-change regressions are advisory warnings; availability loss,
//!   default loss, degradation, dropped rows and every error finding fail.
//! - A missing baseline is a failure naming the explicit `FeatureConformance
//!   --AcceptBaseline` command.

use std::path::Path;

use super::{
	Baseline,
	Contract,
	Derive::{Domain, Input},
	Model::Matrix,
	Render,
};

fn Summarize(Label: &str, Items: &[String]) -> String {
	let Total = Items.len();

	let Shown: Vec<String> = Items
		.iter()
		.take(8)
		.map(|Each| {
			let Clean = Each.replace(['\r', '\n'], " ");

			match Clean.char_indices().nth(260) {
				Some((Index, _)) => format!("{}…", &Clean[..Index]),

				None => Clean,
			}
		})
		.collect();

	if Total > 8 {
		format!(
			"{Label}: {Total} problem(s): {}; …(+{} more)",
			Shown.join("; "),
			Total - 8
		)
	} else {
		format!("{Label}: {Total} problem(s): {}", Shown.join("; "))
	}
}

fn Problems(Matrix: &Matrix, Baseline_Present: bool) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	if !Baseline_Present {
		Out.push(format!(
			"behavior-loss baseline is missing at {}; accept it explicitly with `{}`",
			Contract::BaselinePath,
			Contract::Accept_Baseline_Regen
		));
	}

	for Each in &Matrix.Invariants {
		if !Each.Ok {
			Out.push(format!("invariant {}: {}", Each.ID, Each.Detail));
		}
	}

	for Each in &Matrix.Findings {
		if Each.Severity == "Error" {
			Out.push(format!(
				"{} [{}]: {}",
				Each.Code, Each.Subject, Each.Message
			));
		}
	}

	Out
}

/// Check that the committed conformance artifacts are fresh, every invariant
/// holds, no behavior was lost and no omission is unclassified.
///
/// # Errors
///
/// Returns a summarized message naming every problem class and the exact
/// regeneration commands.
pub fn Check(Root: &Path) -> Result<(), String> {
	let Outcome = Hosted::Derivation::Machine::New()
		.Derive::<Domain>(&Input::New(Root))
		.map_err(|Why| format!("feature conformance derive: {Why}"))?;

	let Matrix = &Outcome.Value;

	let Baseline = Baseline::Read(Root)?;

	let mut Found = Problems(Matrix, Baseline.is_some());

	let Input = Input::New(Root);

	Found.extend(
		crate::Validate::Certificate::Verify_With(
			&Hosted::Derivation::Drift::Declaration::Struct::New(
				Root,
				&Hosted::Provenance::Emit::Generator::New(
					Contract::Generator,
					Contract::Version,
					Contract::DomainID,
					Contract::Regen,
				),
			)
			.With_Label("conformance artifact")
			.With_Outputs(Render::Artifacts(&Input, Matrix))
			.With_Scopes(&[Contract::ArtifactDirectory])
			.With_Certificate(Contract::CertificatePath)
			.With_Fresh_Certificate(Outcome.Certificate.clone()),
			::Generator::Provenance::Digest::Certificate::Resolve_Certificate_Row::Fn(
				&Outcome.Certificate,
				Root,
			),
		)
		.Messages(),
	);

	if Found.is_empty() {
		return Ok(());
	}

	Err(Summarize("feature conformance", &Found))
}

/// Derive and check every invariant without comparing committed files.
///
/// # Errors
///
/// Returns a summarized message when the derivation fails or any invariant,
/// baseline or error finding fails.
pub fn Validate(Root: &Path) -> Result<Matrix, String> {
	let Outcome = Hosted::Derivation::Machine::New()
		.Derive::<Domain>(&Input::New(Root))
		.map_err(|Why| format!("feature conformance derive: {Why}"))?;

	let Matrix = Outcome.Value;

	let Baseline = Baseline::Read(Root)?;

	let Found = Problems(&Matrix, Baseline.is_some());

	if Found.is_empty() {
		return Ok(Matrix);
	}

	Err(Summarize("feature conformance", &Found))
}
