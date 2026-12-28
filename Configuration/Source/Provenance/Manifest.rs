//! # Provenance::Manifest: build, read and render the computed provenance manifest
//!
//! ## Contract
//!
//! - `Build::Fn(Root) -> Manifest`: read `Generation.json` and compute every
//!   entry from the current bytes on disk; retired generator rows are skipped.
//! - `JSON::Fn(&Manifest) -> String`: deterministic pretty JSON with a trailing
//!   newline, field order owned by the model structs.
//! - `Read::Fn(Root) -> Manifest`: parse the checked-in manifest, naming the
//!   regeneration command when it is missing or malformed.
//! - `Write::Fn(Root, &Manifest) -> bool`: write the manifest through
//!   `Hosted::File::WriteChanged` and answer whether it changed.
//!
//! ## Limits
//!
//! - Computes digests only; semantic re-derivation stays with each generator's
//!   own check and certificate.

use std::{collections::BTreeSet, path::Path};

use super::Model::Manifest::Struct as Manifest;

fn Entry(
	Root:&Path,

	ID:&str,

	Producer:&str,

	Version:&str,

	Schema:&str,

	Certificate:&str,

	Regen:&str,

	Policy:&str,

	Inputs:&[String],

	Outputs:&[String],
) -> super::Model::Entry::Struct {
	let mut Seen:BTreeSet<&str> = BTreeSet::new();

	let mut Recorded_Inputs:Vec<super::Model::Digest_Row::Struct> = Vec::new();

	for Input in Inputs {
		if !Seen.insert(Input.as_str()) {
			continue;
		}

		Recorded_Inputs.push(super::Digest::Input(Root, Input));
	}

	let mut Recorded_Outputs:Vec<super::Model::Digest_Row::Struct> = Vec::new();

	let mut Seen_Outputs:BTreeSet<&str> = BTreeSet::new();

	for Output in Outputs {
		if !Seen_Outputs.insert(Output.as_str()) {
			continue;
		}

		// The provenance manifest cannot digest itself: the bytes of
		// `Model/Provenance.json` are the manifest being built, so a recorded
		// digest would be stale the moment the manifest is written. The
		// `Maintain.Provenance` row still declares the output (and its
		// `CheckedIn` policy); `Provenance::Check` accepts the manifest as its
		// own output and the Derivation catalog `Check` owns its freshness.
		if Output.as_str() == super::Contract::Manifest_Relative {
			continue;
		}

		Recorded_Outputs.push(super::Digest::Output(Root, Output));
	}

	// A canonical `Land.Certificate/1` certificate carries the Deriver identity
	// (machine, domain, base input key, final key); project it into the entry
	// so the manifest records the Deriver model without a second certificate
	// shape.
	let (mut Machine, mut Domain, mut Input, mut Key) =
		(String::new(), String::new(), String::new(), String::new());

	if !Certificate.is_empty() {
		if let Ok(Text) = std::fs::read_to_string(Root.join(Certificate)) {
			let Canonical = serde_json::from_str::<serde_json::Value>(&Text)
				.ok()
				.and_then(|Value| {
					Value
						.get("Schema")
						.and_then(serde_json::Value::as_str)
						.map(|Schema| Schema == Hosted::Certificate::Schema)
				})
				.unwrap_or(false);

			if Canonical {
				if let Ok(Cert) = Hosted::Certificate::Parse(&Text) {
					Machine = Cert.Machine;

					Domain = Cert.Domain;

					Input = Cert.Input.0;

					Key = Cert.Key.0;
				}
			}
		}
	}

	super::Model::Entry::Struct {
		ID:ID.to_string(),

		Producer:Producer.to_string(),

		Version:Version.to_string(),

		Schema:Schema.to_string(),

		Machine,

		Domain,

		Input,

		Key,

		Certificate:Certificate.to_string(),

		Regen:Regen.to_string(),

		Policy:Policy.to_string(),

		Inputs:Recorded_Inputs,

		Outputs:Recorded_Outputs,
	}
}

/// Compute the manifest from the ledger and the current bytes on disk.
pub fn Build(Root:&Path) -> Result<Manifest, String> {
	let Ledger = crate::Gate::Generation::Discover::Generation_Read::Fn(Root)?;

	let mut Generators:Vec<super::Model::Entry::Struct> = Vec::new();

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		Generators.push(Entry(
			Root,
			&Row.ID,
			&Row.Producer,
			&Row.Version,
			&Row.Schema,
			&Row.Certificate,
			&Row.Regen,
			&Row.Policy,
			&Row.Inputs,
			&Row.Outputs,
		));
	}

	let mut Artifacts:Vec<super::Model::Entry::Struct> = Vec::new();

	for Row in &Ledger.Artifacts {
		Artifacts.push(Entry(
			Root,
			&Row.ID,
			&Row.Producer,
			&Row.Version,
			&Row.Schema,
			&Row.Certificate,
			&Row.Regen,
			&Row.Policy,
			&Row.Inputs,
			&Row.Outputs,
		));
	}

	Ok(Manifest {
		Schema:super::Contract::Manifest_Schema.to_string(),
		Digest:super::Contract::Digest_Algorithm.to_string(),
		Generator:super::Contract::Generator.to_string(),
		Machine:Hosted::Derivation::MachineVersion.to_string(),
		Ledger:super::Contract::Ledger_Relative.to_string(),
		Generators,
		Artifacts,
	})
}

/// Render the manifest as deterministic pretty JSON with a trailing newline.
pub fn JSON(Manifest:&Manifest) -> Result<String, String> {
	let mut Text = serde_json::to_string_pretty(Manifest)
		.map_err(|Why| format!("provenance manifest: {Why}"))?;

	Text.push('\n');

	Ok(Text)
}

/// Read the checked-in manifest below `Root`.
pub fn Read(Root:&Path) -> Result<Manifest, String> {
	let At = Root.join(super::Contract::Manifest_Relative);

	let Text = std::fs::read_to_string(&At).map_err(|Why| {
		format!(
			"provenance manifest {}: {Why}; regenerate with: {}",
			At.display(),
			super::Contract::Regen_Command
		)
	})?;

	serde_json::from_str(&Text).map_err(|Why| {
		format!(
			"provenance manifest {}: {Why}; regenerate with: {}",
			At.display(),
			super::Contract::Regen_Command
		)
	})
}

/// Write the manifest through `Hosted::File::WriteChanged`; answer whether
/// the bytes changed.
pub fn Write(Root:&Path, Manifest:&Manifest) -> Result<bool, String> {
	let At = Root.join(super::Contract::Manifest_Relative);

	let Text = JSON(Manifest)?;

	Hosted::File::WriteChanged::Fn(&At, &Text)
}
