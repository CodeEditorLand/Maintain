//! # Derivation::FactKeys: the derived key tables as a shared typed domain
//!
//! ## Contract
//!
//! - `Input { Root }`: the repository root holding the typed protocol fact rows
//!   (`Target/Knowledge.redb`) and the authored language-feature route source.
//! - `Output { Keys, Certificate, SCM, Language }`: the typed in-memory
//!   artifacts from `Derive::FactKeys::Compute::Fn`, with the same text and
//!   counts (byte parity).
//! - `Fingerprint` hashes exactly the two input files; `Artifacts` maps `Keys`
//!   and `Certificate` to the generator's committed paths.
//! - `Provenance` stamps the engine certificate with the canonical
//!   `Land.Certificate/1` provenance fields rendered by `Compute::Fn`
//!   (`Generator`, `Inputs`, `Outputs`, `Regen`, `Policy`, `Metadata`), so
//!   `Outcome.Certificate` and the checked-in `Keys.certificate.json` are one
//!   document.
//! - `Encode`/`Decode` serialize the typed output for the optional persistent
//!   cache; a cache hit never re-runs the generator.
//!
//! ## Limits
//!
//! - Writes nothing in `Derive`; `Machine::Emit::<Domain>` is the write path.
//! - Does not change `Derive::FactKeys::Write`/`Check`; those remain the
//!   per-file library/validator helpers and share the same `Compute::Fn`
//!   implementation. The `Maintain FactKeys` CLI handler routes through
//!   `Derivation::Catalog::{Emit_One,Check_One}` for this row.

use std::path::PathBuf;

use Hosted::Derivation::{
	Artifact,
	Context,
	Domain as DerivationDomain,
	Error,
	Fingerprint,
};

/// Typed input of the FactKeys derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {

	pub Root:PathBuf,
}

/// Typed in-memory output of the FactKeys derivation.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {

	pub Keys:String,

	pub Certificate:String,

	pub SCM:Vec<String>,

	pub Language:Vec<String>,
}

/// The FactKeys domain registered with `Hosted::Derivation`.
pub struct Domain;

impl DerivationDomain for Domain {

	type Input = Input;

	type Output = Output;

	const ID:&'static str = crate::Derive::FactKeys::Constants::Domain_ID;

	const VERSION:&'static str = crate::Derive::FactKeys::Constants::Version;

	fn Fingerprint(Input:&Self::Input) -> Result<Fingerprint, Error> {
		use Hosted::Derivation::Incremental::Part;

		let Store = Input.Root.join(Common::Profile::Layout::Build::StoreFile::Const);

		let Protocol = Store::Upstream::VSCodeProtocol::Canonical_Text(&Store)
			.map_err(|Why| {
				Error::Input(
					Self::ID,

					format!(
						"{}: {Why} (regenerate: {})",

						crate::Derive::FactKeys::Constants::ProtocolFact,

						crate::Facts::Regen_Instruction()
					),
				)
			})?;

		let Parts =
			[
				Part::Text(Self::ID),

				Part::Text(Self::VERSION),

				Part::Raw(Protocol.as_bytes()),

				Part::Bare(Input.Root.join(
					crate::Derive::FactKeys::Constants::LanguageRouteSource,
				)),
			];

		Hosted::Derivation::Incremental::Fingerprint_Of(
			Self::ID,

			Self::VERSION,

			&Input.Root.to_string_lossy(),

			&Parts,
		)
	}

	fn Derive(
		Input:&Self::Input,

		_Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
		let Artifacts = crate::Derive::FactKeys::Compute::Fn(&Input.Root)
			.map_err(|Why| Error::Fn(Self::ID, Why))?;

		Ok(Output {
			Keys:Artifacts.Keys,
			Certificate:Artifacts.Certificate,
			SCM:Artifacts.SCM,
			Language:Artifacts.Language,
		})
	}

	fn Encode(Output:&Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes:&[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input:&Self::Input, Output:&Self::Output) -> Vec<Artifact> {
		vec![
			Artifact::New(
				Input.Root.join(crate::Derive::FactKeys::Constants::KeysRust),

				Output.Keys.clone(),
			),

			Artifact::New(
				Input
					.Root
					.join(crate::Derive::FactKeys::Constants::Certificate),

				Output.Certificate.clone(),
			),
		]
	}

	fn Provenance(
		_Input:&Self::Input,

		Output:&Self::Output,

		Certificate:&mut Hosted::Derivation::Certificate,
	) {
		if let Ok(Parsed) = Hosted::Certificate::Parse(&Output.Certificate) {
			Hosted::Certificate::Attach(Certificate, &Parsed);
		}
	}
}

/// Content-addressed base key of the FactKeys derivation for `Root`.
///
/// Uses the shared engine's `Machine::Key_Of` over this domain's
/// `Fingerprint`, so the rendered certificate records exactly the key the
/// engine assigns to `Outcome`.
///
/// # Errors
///
/// Returns the engine's input error when an input file cannot be read.
pub fn Key_Of(Root:&std::path::Path) -> Result<Hosted::Derivation::Key, Error> {

	crate::Derivation::Catalog::Shared_Machine()
		.Key_Of::<Domain>(&Input { Root:Root.to_path_buf() })
}
