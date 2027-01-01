//! # Provenance::Domain: the shared `Hosted::Derivation` domain for the provenance manifest
//!
//! ## Contract
//!
//! - `Domain` implements `Hosted::Derivation::Domain` with `ID =
//!   "Maintain.Provenance"` and `Output = Model::Manifest::Struct`. It projects
//!   no file artifact: the manifest is published as typed
//!   `Derived::ProvenanceLedger` rows in `Target/Knowledge.redb`
//!   (`Manifest::Rows` / `Manifest::Publish`).
//! - `Fingerprint` folds the canonical manifest text (every input and output
//!   digest), so the shared machine's `Key` changes when any covered byte
//!   changes; `Derive` recomputes the typed manifest without writing.
//! - `Machine::Emit::<Domain>` writes no file; `Provenance::Run::Fn` publishes
//!   the typed rows only when they differ.
//! - `Output_Identity` returns the canonical `Manifest::JSON` text bytes, so
//!   the zero-artifact stage cache verifies a `Maintain.Provenance` marker
//!   against the freshly derived manifest digest instead of an empty output
//!   list.
//! - `Provenance` stamps the canonical `Land.Certificate/1` fields: generator
//!   `Maintain Provenance`, the contract regeneration command, `CheckedIn`
//!   policy, one `File` output row for the rendered manifest and entry counts
//!   in `Metadata`.
//!
//! ## Limits
//!
//! - The domain computes digests; semantic freshness remains with each
//!   generator's own certificate/check.

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{
	Artifact,
	Context,
	Domain as Domain_Trait,
	Error,
	Fingerprint,
};

/// The shared provenance derivation domain.
pub struct Domain;

/// The domain input: the Land root to fingerprint.
#[derive(Debug, Clone)]
pub struct Input {
	/// Land repository root.
	pub Root: PathBuf,
}

impl Domain_Trait for Domain {
	type Input = Input;

	type Output = ::Generator::Provenance::Model::Manifest::ModelManifest;

	const ID: &'static str = ::Generator::Provenance::Contract::Domain_ID;

	const VERSION: &'static str =
		::Generator::Provenance::Contract::Domain_Version;

	fn Fingerprint(Input: &Input) -> Result<Fingerprint, Error> {
		let Manifest = super::Manifest::Build(&Input.Root)
			.map_err(|Why| Error::Input(Self::ID, Why))?;

		let Text = super::Manifest::JSON(&Manifest)
			.map_err(|Why| Error::Input(Self::ID, Why))?;

		let mut Fingerprint = Fingerprint::New();

		Fingerprint.Text(::Generator::Provenance::Contract::Manifest_Schema);

		Fingerprint.Text(&Text);

		Ok(Fingerprint)
	}

	fn Derive(
		Input: &Input,

		_Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		super::Manifest::Build(&Input.Root)
			.map_err(|Why| Error::Fn(Self::ID, Why))
	}

	fn Provenance(
		_Input: &Input,

		Output: &Self::Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		Certificate.Generator =
			::Generator::Provenance::Contract::Generator.to_string();

		Certificate.Regen =
			::Generator::Provenance::Contract::Regen_Command.to_string();

		Certificate.Policy = String::from("CheckedIn");

		Certificate.Outputs = Vec::new();

		Certificate.Invariants = vec![Hosted::Certificate::Invariant {
			ID: String::from("Entries"),

			Ok: !Output.Generators.is_empty() || !Output.Artifacts.is_empty(),

			Detail: format!(
				"generators={} artifacts={}",
				Output.Generators.len(),
				Output.Artifacts.len()
			),
		}];

		let mut Metadata = BBTreeMap::new();

		Metadata.insert(
			String::from("Generators"),
			serde_json::json!(Output.Generators.len()),
		);

		Metadata.insert(
			String::from("Artifacts"),
			serde_json::json!(Output.Artifacts.len()),
		);

		Metadata.insert(
			String::from("Schema"),
			serde_json::Value::String(Output.Schema.clone()),
		);

		Certificate.Metadata = Metadata;
	}

	fn Artifacts(Input: &Input, Output: &Self::Output) -> Vec<Artifact> {
		let _ = (Input, Output);

		Vec::new()
	}

	fn Output_Identity(Output: &Self::Output) -> Option<Vec<u8>> {
		super::Manifest::JSON(Output).ok().map(String::into_bytes)
	}
}
