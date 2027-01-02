//! # Provenance::Manifest: build and render the fresh in-memory provenance manifest
//!
//! ## Contract
//!
//! - `Build::Fn(Root) -> Manifest`: read the typed generation-ledger view
//!   (`Registry::Ledger::Fn()`) and compute every entry from the current bytes
//!   on disk; retired generator rows are skipped.
//! - `Build_From(Root, &Ledger) -> Manifest`: the same over an explicit ledger
//!   view. Every ledger entry hashes its own declared inputs, outputs and
//!   certificate independently, so the entries run concurrently on the shared
//!   Maintain rayon pool through `Runtime::Pool::Ordered::Each::Fn` (bounded by
//!   the memory-aware Maintain topology) and are collected in ledger order; the
//!   manifest bytes are identical to a sequential pass. One `Digest::Session::Struct`
//!   is shared by every entry, so a declared input, output, section, file,
//!   directory or glob repeated across rows is hashed once per build; file,
//!   directory and glob digests still delegate to `Hosted::Digest::Tree` (and
//!   its `Hosted::Scan` subtree reuse), so the recorded manifest bytes and
//!   digests are unchanged.
//! - `JSON::Fn(&Manifest) -> String`: deterministic pretty JSON with a trailing
//!   newline, field order owned by the model structs.
//! - `MUST NOT` persist the manifest: the computed value is an in-memory digest
//!   helper (for example the gate stage's manifest digest); certificate
//!   freshness and generator dry-runs/gates own persisted freshness.
//!
//! ## Limits
//!
//! - Computes digests only; semantic re-derivation stays with each generator's
//!   own check and certificate.

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use ::Generator::Provenance::Model::Manifest::ModelManifest as Manifest;

fn Entry(
	Root: &Path,

	ID: &str,

	Producer: &str,

	Version: &str,

	Schema: &str,

	Certificate: &str,

	Regen: &str,

	Policy: &str,

	Inputs: &[String],

	Outputs: &[String],

	Session: &::Generator::Provenance::Digest::Session::Struct<'_>,
) -> ::Generator::Provenance::Model::Entry::ModelEntryRow {
	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

	let mut Recorded_Inputs: Vec<
		::Generator::Provenance::Model::Digest_Row::ModelDigest_RowRow,
	> = Vec::new();

	for Input in Inputs {
		if !Seen.insert(Input.as_str()) {
			continue;
		}

		Recorded_Inputs.push(Session.Input(Input));
	}

	let mut Recorded_Outputs: Vec<
		::Generator::Provenance::Model::Digest_Row::ModelDigest_RowRow,
	> = Vec::new();

	let mut Seen_Outputs: BBTreeSet<&str> = BBTreeSet::new();

	for Output in Outputs {
		if !Seen_Outputs.insert(Output.as_str()) {
			continue;
		}

		Recorded_Outputs.push(Session.Output(Output));
	}

	// A canonical `Land.Certificate/1` certificate carries the Deriver identity
	// (machine, domain, base input key, final key); project it into the entry
	// so the manifest records the Deriver model without a second certificate
	// shape.
	let (mut Machine, mut Domain, mut Input, mut Key) =
		(String::new(), String::new(), String::new(), String::new());

	if !Certificate.is_empty() {
		if let Ok(Cert) = Hosted::Certificate::Read(Root, Certificate) {
			if Cert.Schema == Hosted::Certificate::Schema {
				Machine = Cert.Machine;

				Domain = Cert.Domain;

				Input = Cert.Input.0;

				Key = Cert.Key.0;
			}
		}
	}

	::Generator::Provenance::Model::Entry::ModelEntryRow {
		ID: ID.to_string(),

		Producer: Producer.to_string(),

		Version: Version.to_string(),

		Schema: Schema.to_string(),

		Machine,

		Domain,

		Input,

		Key,

		Certificate: Certificate.to_string(),

		Regen: Regen.to_string(),

		Policy: Policy.to_string(),

		Inputs: Recorded_Inputs,

		Outputs: Recorded_Outputs,
	}
}

/// Compute the manifest from the ledger and the current bytes on disk.
pub fn Build(Root: &Path) -> Result<Manifest, String> {
	Build_From(Root, &crate::Registry::Ledger::Fn())
}

/// Compute the manifest from an explicit ledger view and the current bytes on
/// disk.
pub fn Build_From(
	Root: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,
) -> Result<Manifest, String> {
	let Snapshot = match Uses_Derived(Ledger) {
		true => ::Generator::Provenance::Digest::Section::Open_Derived_Snapshot::Fn(Root),

		false => None,
	};

	// One digest session shared by every entry: repeated declared inputs,
	// outputs, directories, globs and derived sections are hashed once and the
	// session is `Sync` for the parallel entry executor below.
	let Session =
		::Generator::Provenance::Digest::Session::Struct::New(Root, Snapshot.as_ref());

	// Each entry's digests are independent file and read-only store reads, so
	// the entries hash concurrently; the ordered executor returns them in
	// ledger order, keeping the manifest field order and bytes deterministic.
	let Active: Vec<&_> = Ledger
		.Generators
		.iter()
		.filter(|Row| Row.Status != "Retired")
		.collect();

	let Generators: Vec<::Generator::Provenance::Model::Entry::ModelEntryRow> =
		::Runtime::Pool::Ordered::Each::Fn(&Active, |Row| {
			Ok::<_, String>(Entry(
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
				&Session,
			))
		})?;

	let Artifacts: Vec<::Generator::Provenance::Model::Entry::ModelEntryRow> =
		::Runtime::Pool::Ordered::Each::Fn(&Ledger.Artifacts, |Row| {
			Ok::<_, String>(Entry(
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
				&Session,
			))
		})?;

	Ok(Manifest {
		Schema: Contract::Manifest_Schema.to_string(),
		Digest: Contract::Digest_Algorithm.to_string(),
		Generator: Contract::Generator.to_string(),
		Machine: Hosted::Derivation::MachineVersion.to_string(),
		Ledger: Contract::Ledger_Relative.to_string(),
		Generators,
		Artifacts,
	})
}

fn Uses_Derived(Ledger: &crate::Registry::Ledger::RegistryLedgerRow) -> bool {
	Ledger
		.Generators
		.iter()
		.map(|Row| (&Row.Inputs, &Row.Outputs))
		.chain(
			Ledger
				.Artifacts
				.iter()
				.map(|Artifact| (&Artifact.Inputs, &Artifact.Outputs)),
		)
		.any(|(Inputs, Outputs)| {
			Inputs.iter().chain(Outputs.iter()).any(|Path| {
				::Generator::Provenance::Digest::Section::Derived_Path::Fn(Path)
			})
		})
}

/// Render the manifest as deterministic pretty text for in-memory digests.
pub fn JSON(Manifest: &Manifest) -> Result<String, String> {
	let mut Text = serde_json::to_string_pretty(Manifest)
		.map_err(|Why| format!("provenance manifest: {Why}"))?;

	Text.push('\n');

	Ok(Text)
}

use ::Generator::Provenance::Contract;