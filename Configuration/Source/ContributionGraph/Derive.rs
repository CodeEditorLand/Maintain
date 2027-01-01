//! # ContributionGraph::Derive: the shared-derivation domain adapter
//!
//! ## Contract
//!
//! - `Domain` implements `Hosted::Derivation::Domain` with `ID =
//!   "Maintain.ContributionGraph"` and `VERSION = "contribution-graph/1"`.
//! - `Input { Root }` is the Land root; `Fingerprint` hashes the five canonical
//!   fact files plus the compiled profile descriptor rows.
//! - `Derive` is pure (reads only the fingerprinted inputs), records every
//!   aggregate finding through `Context::Finding`, and returns the typed
//!   `Graph`.
//! - `Artifacts` projects the Rust/TS tables, report and certificate.
//! - `Encode`/`Decode` persist the graph JSON for the machine's cache.
//!
//! ## Limits
//!
//! - No nested `Context::Derive` calls: the fact tables are already the
//!   canonical Rest outputs, not derivation domains in this machine.

use std::path::{Path, PathBuf};

use Hosted::Derivation::{
	Artifact,
	Context,
	Domain as DeriveDomain,
	Error,
	Fingerprint,
};
use ::ContributionGraph::{Facts, Model::Graph};

use super::{Compute, Liveness, Render};

/// Input of the contribution graph domain.
#[derive(Clone, Debug, Default)]
pub struct Input {
	pub Root: PathBuf,
}

impl Input {
	pub fn New(Root: impl Into<PathBuf>) -> Self { Input { Root: Root.into() } }
}

/// The contribution graph derivation domain.
pub struct Domain;

impl DeriveDomain for Domain {
	type Input = Input;

	type Output = Graph;

	const ID: &'static str = Render::Domain_ID;

	const VERSION: &'static str = Render::Domain_Version;

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		use Hosted::Derivation::Incremental::Part;

		let Profiles = Liveness::Profiles();

		let Profile_Bytes = serde_json::to_vec(&Profiles).map_err(|Why| {
			Error::Fn(
				Self::ID,
				format!("contribution profile fingerprint: {Why}"),
			)
		})?;

		let mut Parts: Vec<Part> = Vec::with_capacity(
			Facts::FactPaths.len() + Facts::Store_Tables.len() + 1,
		);

		for (_, Relative) in Facts::FactPaths {
			Parts.push(Part::Bare(Input.Root.join(Relative)));
		}

		for (_, Bytes) in
			::Generator::ContributionGraph::Facts::Store_Rows(&Input.Root)
				.map_err(|Why| Error::Fn(Self::ID, Why))?
		{
			Parts.push(Part::Bytes(Bytes));
		}

		Parts.push(Part::Bytes(Profile_Bytes));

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

		let Profiles = Liveness::Profiles();

		let Computed = Compute::Fn(&Facts, &Profiles);

		for Each in &Computed.Findings {
			Context.Finding(
				match Each.Severity {
					"Error" => Hosted::Derivation::Severity::Error,

					"Warning" => Hosted::Derivation::Severity::Warning,

					_ => Hosted::Derivation::Severity::Note,
				},
				Each.Code.as_str(),
				Each.Message.as_str(),
				Each.Subject.as_deref(),
			);
		}

		Ok(Computed.Graph)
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

/// Derive the graph through the shared catalog machine without writing
/// artifacts. The shared machine carries the facts prelude, so Rest facts are
/// refreshed before the key is computed and memoization survives across calls.
pub fn Derive(
	Root: &Path,
) -> Result<Hosted::Derivation::Outcome<Graph>, Error> {
	crate::Derivation::Catalog::Shared_Machine()
		.Derive::<Domain>(&Input::New(Root))
}

/// Derive the graph through the shared catalog machine and write changed
/// artifacts write-if-changed.
pub fn Emit(Root: &Path) -> Result<Hosted::Derivation::Emission<Graph>, Error> {
	crate::Derivation::Catalog::Shared_Machine()
		.Emit::<Domain>(&Input::New(Root))
}
