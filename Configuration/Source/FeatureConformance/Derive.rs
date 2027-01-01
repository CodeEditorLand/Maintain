//! # FeatureConformance::Derive: the shared-derivation domain adapter
//!
//! ## Contract
//!
//! - `Domain` implements `Hosted::Derivation::Domain` with `ID =
//!   "Maintain.FeatureConformance"` and `VERSION = "feature-conformance/2"`.
//! - `Input { Root }` is the Land root; `Fingerprint` hashes the domain id,
//!   version, the owning manifests, the profile sources, the FeatureCore and
//!   FeatureConformance source trees and the committed typed baseline
//!   projection bytes (or a missing marker before the first explicit
//!   acceptance).
//! - `Derive` is pure: it obtains the canonical `FeatureCore::Model::Core`
//!   through `Context.Derive::<FeatureCore::Derive::Domain>` (recording the
//!   graph as a predecessor and folding its key), projects the normalized facts
//!   (`Facts::From_Core`, baseline, fork scan), `Compute::Fn` joins and
//!   classifies, and every matrix finding is recorded through
//!   `Context::Finding` with its severity, code, message and subject.
//! - `Provenance` stamps the same canonical fields as the committed
//!   certificate; `Encode`/`Decode` persist the typed matrix for the machine's
//!   cache; `Artifacts` renders the human-readable `Report.md` and the
//!   canonical `Certificate.json` (the matrix itself is a typed in-memory view
//!   over the canonical FeatureCore graph; no JSON matrix is emitted).
//!
//! ## Limits
//!
//! - `Machine::Emit::<Domain>` is the only write path for the generated
//!   artifacts; the baseline is written only by the explicit `Baseline::Write`
//!   (`--AcceptBaseline`).
//! - `Derive` never writes and never parses generated outputs back.

use std::path::{Path, PathBuf};

use Hosted::Derivation::{
	Artifact,
	Context,
	Domain as DerivationDomain,
	Error,
	Fingerprint,
};

use super::{Compute, Contract, Facts, Model::Matrix, Render};

/// Input of the conformance domain: the Land root.
#[derive(Clone, Debug, Default)]
pub struct Input {
	pub Root: PathBuf,
}

impl Input {
	pub fn New(Root: impl Into<PathBuf>) -> Self { Input { Root: Root.into() } }
}

/// The feature conformance derivation domain.
pub struct Domain;

impl DerivationDomain for Domain {
	type Input = Input;

	type Output = Matrix;

	const ID: &'static str = Contract::DomainID;

	const VERSION: &'static str = Contract::Version;

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Out = Fingerprint::New();

		Out.Text(Self::ID);

		Out.Text(Self::VERSION);

		for Relative in Contract::FingerprintFiles {
			Out.Path(&Contract::Join(&Input.Root, Relative))?;
		}

		for Relative in Contract::FingerprintDirectories {
			let Files = crate::FeatureCore::Contract::Directory_Files(
				&Input.Root,
				Relative,
			)
			.map_err(|Cause| Error::Input(Self::ID, Cause))?;

			Out.Text(Relative);

			for File in Files {
				Out.Path(&Contract::Join(&Input.Root, &File))?;
			}
		}

		Out.Text("Baseline");

		let Baseline = Contract::Join(&Input.Root, Contract::BaselinePath);

		match std::fs::read(&Baseline) {
			Ok(Bytes) => {
				Out.Bytes(&Bytes);
			},

			Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {
				Out.Text("<missing>");
			},

			Err(Why) => {
				return Err(Error::Input(
					Self::ID,
					format!("{}: {Why}", Baseline.display()),
				));
			},
		}

		Ok(Out)
	}

	fn Derive(
		Input: &Self::Input,

		Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Upstream = Context
			.Derive::<crate::FeatureCore::Derive::Domain>(
				&crate::FeatureCore::Derive::Input::New(Input.Root.clone()),
			)
			.map_err(|Why| Error::Fn(Self::ID, Why.to_string()))?;

		let Facts = Facts::From_Core(&Upstream.Value, &Input.Root)
			.map_err(|Why| Error::Fn(Self::ID, Why))?;

		let Matrix =
			Compute::Fn(&Facts).map_err(|Why| Error::Fn(Self::ID, Why))?;

		for Each in &Matrix.Findings {
			Context.Finding(
				match Each.Severity.as_str() {
					"Error" => Hosted::Derivation::Severity::Error,

					"Warning" => Hosted::Derivation::Severity::Warning,

					_ => Hosted::Derivation::Severity::Note,
				},
				Each.Code.as_str(),
				Each.Message.as_str(),
				Some(Each.Subject.as_str()),
			);
		}

		Ok(Matrix)
	}

	fn Provenance(
		Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		Render::Stamp_Provenance(Input, Output, Certificate);
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input: &Self::Input, Output: &Self::Output) -> Vec<Artifact> {
		Render::Artifacts(Input, Output)
	}
}

/// Derive the conformance matrix through the shared catalog machine without
/// writing artifacts.
///
/// # Errors
///
/// Returns the engine error when the derivation fails.
pub fn Derive(
	Root: &Path,
) -> Result<Hosted::Derivation::Outcome<Matrix>, Error> {
	crate::Derivation::Catalog::Shared_Machine()
		.Derive::<Domain>(&Input::New(Root))
}

/// Derive and write changed artifacts write-if-changed through the shared
/// catalog machine.
///
/// # Errors
///
/// Returns the engine error when the derivation or emission fails.
pub fn Emit(
	Root: &Path,
) -> Result<Hosted::Derivation::Emission<Matrix>, Error> {
	crate::Derivation::Catalog::Shared_Machine()
		.Emit::<Domain>(&Input::New(Root))
}
