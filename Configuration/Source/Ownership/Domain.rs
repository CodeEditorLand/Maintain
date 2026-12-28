//! # Ownership::Domain: the shared `Hosted::Derivation` domain for the ownership map
//!
//! ## Contract
//!
//! - `Domain` implements `Hosted::Derivation::Domain` with `ID =
//!   "Maintain.Ownership"` and `Output = Model::Map`.
//! - `Fingerprint` folds the schema and all three rendered projections, so the
//!   shared machine's key changes when any declaration or fact row changes.
//! - `Derive` rejects blocking build-order findings first
//!   (`Build::Order::Check`), then collects the map without writing;
//!   `Artifacts` returns the Rust, TypeScript and TOML projections for
//!   `Machine::{Emit,Check}`.
//! - `Provenance` stamps the canonical `Land.Certificate/1` generator, regen,
//!   policy, invariants and row counts.
//!
//! ## Limits
//!
//! - Semantic freshness of each artifact stays with the owning generator's
//!   certificate/gate; this domain owns the ownership map and its gate.

use std::path::PathBuf;

use Hosted::Derivation::{
	Artifact,
	Context,
	Domain as Domain_Trait,
	Error,
	Fingerprint,
};

/// The shared ownership map derivation domain.
pub struct Domain;

/// The domain input: the Land root to collect.
#[derive(Debug, Clone)]
pub struct Input {

	/// Land repository root.
	pub Root:PathBuf,
}

impl Domain_Trait for Domain {

	type Input = Input;

	type Output = super::Model::Map;

	const ID:&'static str = super::Contract::Domain_ID;

	const VERSION:&'static str = super::Contract::Domain_Version;

	fn Fingerprint(Input:&Input) -> Result<Fingerprint, Error> {
		let Map = super::Collect::Build(&Input.Root)
			.map_err(|Why| Error::Input(Self::ID, Why))?;

		let Rust = super::Render::Rust(&Map)
			.map_err(|Why| Error::Input(Self::ID, Why))?;

		let TypeScript = super::Render::TypeScript(&Map)
			.map_err(|Why| Error::Input(Self::ID, Why))?;

		let TOML = super::Render::TOML(&Map)
			.map_err(|Why| Error::Input(Self::ID, Why))?;

		let mut Fingerprint = Fingerprint::New();

		Fingerprint.Text(super::Contract::Schema);

		Fingerprint.Text(&Rust);

		Fingerprint.Text(&TypeScript);

		Fingerprint.Text(&TOML);

		Ok(Fingerprint)
	}

	fn Derive(
		Input:&Input,

		_Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
		crate::Build::Order::Check(&Input.Root)
			.map_err(|Why| Error::Fn(Self::ID, Why))?;

		super::Collect::Build(&Input.Root)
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

		Certificate.Outputs = Vec::new();

		Certificate.Invariants = vec![Hosted::Certificate::Invariant {
			ID:String::from("Artifacts"),

			Ok:!Output.Artifacts.is_empty(),

			Detail:format!(
				"artifacts={} producers={} findings={}",

				Output.Artifacts.len(),

				Output.Producers.len(),

				Output.Findings.len()
			),
		}];

		let mut Metadata = std::collections::BTreeMap::new();

		Metadata.insert(
			String::from("Artifacts"),

			serde_json::json!(Output.Artifacts.len()),
		);

		Metadata.insert(
			String::from("Producers"),

			serde_json::json!(Output.Producers.len()),
		);

		Metadata.insert(
			String::from("Findings"),

			serde_json::json!(Output.Findings.len()),
		);

		Metadata.insert(
			String::from("Schema"),

			serde_json::Value::String(Output.Schema.clone()),
		);

		Certificate.Metadata = Metadata;
	}

	fn Artifacts(Input:&Input, Output:&Self::Output) -> Vec<Artifact> {
		let mut Out:Vec<Artifact> = Vec::new();

		if let Ok(Text) = super::Render::Rust(Output) {
			Out.push(Artifact::New(
				Input.Root.join(super::Contract::Rust_Projection_Relative),

				Text,
			));
		}

		if let Ok(Text) = super::Render::TypeScript(Output) {
			Out.push(Artifact::New(
				Input
					.Root
					.join(super::Contract::TypeScript_Projection_Relative),

				Text,
			));
		}

		if let Ok(Text) = super::Render::TOML(Output) {
			Out.push(Artifact::New(
				Input.Root.join(super::Contract::Map_Artifact_Relative),

				Text,
			));
		}

		Out
	}
}
