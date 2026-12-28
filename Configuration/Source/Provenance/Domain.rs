//! # Provenance::Domain: the shared `Hosted::Derivation` domain for the provenance manifest
//!
//! ## Contract
//!
//! - `Domain` implements `Hosted::Derivation::Domain` with `ID =
//!   "Maintain.Provenance"`, `Output = Model::Manifest::Struct` and one
//!   `Artifacts` projection: `Element/Maintain/Model/Provenance.json`.
//! - `Fingerprint` folds the canonical manifest text (every input and output
//!   digest), so the shared machine's `Key` changes when any covered byte
//!   changes; `Derive` recomputes the typed manifest without writing.
//! - `Machine::Emit::<Domain>` writes the manifest only when its bytes differ.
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
	pub Root:PathBuf,
}

impl Domain_Trait for Domain {
	type Input = Input;

	type Output = super::Model::Manifest::Struct;

	const ID:&'static str = super::Contract::Domain_ID;

	const VERSION:&'static str = super::Contract::Domain_Version;

	fn Fingerprint(Input:&Input) -> Result<Fingerprint, Error> {
		let Manifest = super::Manifest::Build(&Input.Root)
			.map_err(|Why| Error::Input(Self::ID, Why))?;

		let Text = super::Manifest::JSON(&Manifest)
			.map_err(|Why| Error::Input(Self::ID, Why))?;

		let mut Fingerprint = Fingerprint::New();

		Fingerprint.Text(super::Contract::Manifest_Schema);

		Fingerprint.Text(&Text);

		Ok(Fingerprint)
	}

	fn Derive(
		Input:&Input,

		_Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
		super::Manifest::Build(&Input.Root)
			.map_err(|Why| Error::Fn(Self::ID, Why))
	}

	fn Provenance(
		_Input:&Input,

		Output:&Self::Output,

		Certificate:&mut Hosted::Derivation::Certificate,
	) {
		Certificate.Generator = super::Contract::Generator.to_string();

		Certificate.Regen = super::Contract::Regen_Command.to_string();

		Certificate.Policy = String::from("CheckedIn");

		if let Ok(Text) = super::Manifest::JSON(Output) {
			Certificate.Outputs = vec![
				Hosted::Certificate::DigestRow::From_Text(
					super::Contract::Manifest_Relative,
					&Text,
				)
				.With_Policy("CheckedIn"),
			];
		}

		Certificate.Invariants = vec![Hosted::Certificate::Invariant {
			ID:String::from("Entries"),

			Ok:!Output.Generators.is_empty() || !Output.Artifacts.is_empty(),

			Detail:format!(
				"generators={} artifacts={}",
				Output.Generators.len(),
				Output.Artifacts.len()
			),
		}];

		let mut Metadata = std::collections::BTreeMap::new();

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

	fn Artifacts(Input:&Input, Output:&Self::Output) -> Vec<Artifact> {
		match super::Manifest::JSON(Output) {
			Ok(Text) => {
				vec![Artifact::New(
					Input.Root.join(super::Contract::Manifest_Relative),
					Text,
				)]
			},

			Err(_) => Vec::new(),
		}
	}
}
