//! # LanguageAssociations::Derive: the shared-derivation domain adapter
//!
//! ## Contract
//!
//! - `Domain` implements `Hosted::Derivation::Domain` with `ID =
//!   "Maintain.LanguageAssociations"` and `VERSION =
//!   "language-associations/1"`.
//! - `Input { Root }` is the Land root; `Fingerprint` hashes the domain id,
//!   version, the Rest contribution fact and the authored supplemental manifest
//!   bytes.
//! - `Derive` is pure: `Facts::Fn` reads the two fingerprinted inputs,
//!   `Compute::Fn` normalizes them, and every non-fatal finding is recorded
//!   through `Context::Finding`.
//! - `Artifacts` projects the generated Rust table and certificate;
//!   `Provenance` stamps the same fields as the committed certificate;
//!   `Encode`/`Decode` persist the typed output for the machine's cache.
//!
//! ## Limits
//!
//! - No nested `Context::Derive`: the Rest contribution fact is an upstream
//!   fact table, not a derivation domain in this machine.
//! - `Machine::Emit::<Domain>` is the only write path; `Derive` never writes.

use std::path::{Path, PathBuf};

use Hosted::Derivation::{
	Artifact,
	Context,
	Domain as DerivationDomain,
	Error,
	Fingerprint,
};
use ::LanguageAssociations::{Compute, Facts};

use super::Render;

/// Input of the language-association domain.
#[derive(Clone, Debug, Default)]
pub struct Input {
	pub Root: PathBuf,
}

impl Input {
	pub fn New(Root: impl Into<PathBuf>) -> Self { Input { Root: Root.into() } }
}

/// The language-association derivation domain.
pub struct Domain;

impl DerivationDomain for Domain {
	type Input = Input;

	type Output = ::LanguageAssociations::Model::Output;

	const ID: &'static str = "Maintain.LanguageAssociations";

	const VERSION: &'static str = "language-associations/1";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		use Hosted::Derivation::Incremental::Part;

		let Contribution_Value = Store::Upstream::Contribution::Value(
			&Input.Root.join(Facts::Contribution_Path),
		)
		.map_err(|Why| Error::Input(Self::ID, Why))?;

		let Contribution_Text = serde_json::to_string(&Contribution_Value)
			.map_err(|Why| Error::Input(Self::ID, Why.to_string()))?;

		let Parts = [
			Part::Text(Self::ID),
			Part::Text(Self::VERSION),
			Part::Text(&Contribution_Text),
			Part::Bare(Input.Root.join(Facts::Supplemental_Path)),
		];

		Hosted::Derivation::Incremental::Fingerprint_Of(
			Self::ID,
			Self::VERSION,
			&Input.Root.to_string_lossy(),
			&Parts,
		)
	}

	fn Derive(
		Input: &Self::Input,

		Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Facts =
			Facts::Fn(&Input.Root).map_err(|Why| Error::Fn(Self::ID, Why))?;

		let Computed =
			Compute::Fn(&Facts).map_err(|Why| Error::Fn(Self::ID, Why))?;

		for Each in &Computed.Findings {
			Context.Finding(
				match Each.Severity.as_str() {
					"Error" => Hosted::Derivation::Severity::Error,

					"Warning" => Hosted::Derivation::Severity::Warning,

					_ => Hosted::Derivation::Severity::Note,
				},
				Each.Code.as_str(),
				Each.Message.as_str(),
				Each.Subject.as_deref(),
			);
		}

		Ok(Computed)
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

/// Derive the language-association tables through the shared catalog machine
/// without writing artifacts.
pub fn Derive(
	Root: &Path,
) -> Result<
	Hosted::Derivation::Outcome<::LanguageAssociations::Model::Output>,
	Error,
> {
	crate::Derivation::Catalog::Shared_Machine()
		.Derive::<Domain>(&Input::New(Root))
}

/// Derive and write changed artifacts write-if-changed through the shared
/// catalog machine.
pub fn Emit(
	Root: &Path,
) -> Result<
	Hosted::Derivation::Emission<::LanguageAssociations::Model::Output>,
	Error,
> {
	crate::Derivation::Catalog::Shared_Machine()
		.Emit::<Domain>(&Input::New(Root))
}
