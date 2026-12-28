//! # WorkspaceTopology::Domain: the shared `Hosted::Derivation` domain for the workspace topology
//!
//! ## Contract
//!
//! - `Domain` implements `Hosted::Derivation::Domain` with `ID =
//!   "Maintain.WorkspaceTopology"` and `Output = Model::Map`.
//! - `Fingerprint` folds the schema and both rendered typed projections.
//! - `Derive` collects the topology without writing; `Artifacts` returns the
//!   typed projections plus every owned manifest text (write-if-changed through
//!   `Machine::Emit`).
//! - `Provenance` stamps the canonical `Land.Certificate/1` generator, regen,
//!   policy, invariants and row counts.
//!
//! ## Limits
//!
//! - Manifest section splicing is owned by `Emit::Projected_Texts`; semantic
//!   freshness of generated artifacts stays with their owning generators.

/// The shared workspace topology derivation domain.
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

		let mut Fingerprint = Fingerprint::New();

		Fingerprint.Text(super::Contract::Schema);

		Fingerprint.Text(&Rust);

		Fingerprint.Text(&TypeScript);

		Ok(Fingerprint)
	}

	fn Derive(
		Input:&Input,

		_Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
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
			ID:String::from("Projections"),

			Ok:!Output.Packages.is_empty() && !Output.Crates.is_empty(),

			Detail:format!(
				"packages={} crates={} exports={} tsconfig-paths={} \
				 source-aliases={} workspace-dependencies={} crate-edges={}",
				Output.Packages.len(),

				Output.Crates.len(),

				Output.Exports.len(),

				Output.Tsconfig_Paths.len(),

				Output.Source_Aliases.len(),

				Output.Workspace_Dependencies.len(),

				Output.Crate_Edges.len()
			),
		}];

		let mut Metadata = std::collections::BTreeMap::new();

		for (Name, Value) in [
			("Packages", Output.Packages.len()),

			("Exports", Output.Exports.len()),

			("PackageDependencies", Output.Dependencies.len()),

			("ExternalPins", Output.Pins.len()),

			("TsconfigPaths", Output.Tsconfig_Paths.len()),

			("SourceAliases", Output.Source_Aliases.len()),

			("Crates", Output.Crates.len()),

			("WorkspaceDependencies", Output.Workspace_Dependencies.len()),

			("CrateEdges", Output.Crate_Edges.len()),

			("OwnershipInputs", Output.Ownership_Inputs.len()),
		] {
			Metadata.insert(Name.to_string(), serde_json::json!(Value));
		}

		Metadata.insert(
			String::from("Schema"),

			serde_json::Value::String(Output.Schema.clone()),
		);

		Certificate.Metadata = Metadata;
	}

	fn Artifacts(Input:&Input, Output:&Self::Output) -> Vec<Artifact> {
		let mut Out:Vec<Artifact> = Vec::new();

		if let Ok(Texts) = super::Emit::Projected_Texts(&Input.Root, Output) {
			for (Relative, Text) in Texts {
				Out.push(Artifact::New(Input.Root.join(Relative), Text));
			}
		}

		Out
	}
}

use std::path::PathBuf;

use Hosted::Derivation::{
	Artifact,
	Context,
	Domain as Domain_Trait,
	Error,
	Fingerprint,
};
