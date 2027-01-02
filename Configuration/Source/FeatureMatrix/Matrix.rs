//! # FeatureMatrix::Matrix: the thin gate/knowledge view over the FeatureCore graph
//!
//! ## Contract
//!
//! - `Matrix`: the typed in-memory view of the canonical
//!   `FeatureCore::Model::Core` joined with Mountain's Cargo `cfg(feature)`
//!   gate counts and the Rest fact knowledge counts. It carries no second
//!   feature, capability or profile row table: identity, dependencies, profiles
//!   and capabilities stay in `FeatureCore` (and its `FeatureGraph` redb rows).
//! - `FeatureGateRow`: one Mountain Cargo gate's projection (`Name`,
//!   `Category`, `CfgRefs`, `SelectedCount`, `DefaultMember`,
//!   `UmbrellaMember`).
//! - `Digest_Of`: SHA-256 of the compact JSON with `Digest` cleared, through
//!   `Hosted::Digest::Bytes` (in-memory determinism only; never written).
//! - `Stamp` / `Certificate_JSON`: canonical `Land.Certificate/1` provenance
//!   keyed by the engine's `Machine::Key_Of::<Domain>`; the certificate is the
//!   only artifact emitted by the FeatureMatrix domain. Input entries and hashes
//!   come from the canonical SourceInventory file-fact owner
//!   (`SourceInventory::File_Facts::Fingerprint_Files`/`Digest_Row`/`Missing_Row`),
//!   preserving the declared fixed order and byte-identical digest rows.
//!
//! ## Limits
//!
//! - Holds the view rows only; `Derive` owns reading and joining, `Validate`
//!   owns the invariant and gap decisions.

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

/// One Mountain Cargo feature gate in the matrix view.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FeatureGateRow {
	pub Name: String,

	pub CfgRefs: usize,

	pub SelectedCount: usize,

	pub DefaultMember: bool,

	pub UmbrellaMember: bool,

	pub Category: String,
}

/// The VS Code knowledge counts the matrix publishes.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct KnowledgeRow {
	pub Counts: BBTreeMap<String, usize>,

	pub ServicesBySide: BBTreeMap<String, usize>,

	pub ChannelsBySide: BBTreeMap<String, usize>,

	pub CommandsBySide: BBTreeMap<String, usize>,
}

/// One structural invariant that must hold.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct InvariantRow {
	pub ID: String,

	pub Ok: bool,

	pub Detail: String,
}

/// One non-fatal gap or follow-up the matrix reports.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GapRow {
	pub ID: String,

	pub Detail: String,
}

/// Summary counts of the view.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CountsRow {
	pub Profiles: usize,

	pub Features: usize,

	pub FeaturesSelected: usize,

	pub FeaturesOptIn: usize,

	pub Capabilities: usize,

	pub KnowledgeRows: usize,
}

/// The complete feature-gate x knowledge view over the canonical graph.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Matrix {
	pub Version: String,

	pub Domain: String,

	pub Features: Vec<FeatureGateRow>,

	pub Knowledge: KnowledgeRow,

	pub Invariants: Vec<InvariantRow>,

	pub Gaps: Vec<GapRow>,

	pub Counts: CountsRow,

	pub Digest: String,
}

impl Matrix {
	/// Whether every structural invariant holds.
	pub fn Ok(&self) -> bool { self.Invariants.iter().all(|Each| Each.Ok) }
}

/// SHA-256 of the compact matrix JSON with `Digest` cleared.
///
/// # Errors
///
/// Returns a message when the matrix cannot be serialised.
pub fn Digest_Of(Matrix: &Matrix) -> Result<String, String> {
	let mut Copy = Matrix.clone();

	Copy.Digest.clear();

	let Text = serde_json::to_string(&Copy)
		.map_err(|Cause| format!("feature matrix digest: {Cause}"))?;

	Ok(Hosted::Digest::Bytes::Fn(Text.as_bytes()))
}

/// Fill the canonical `Land.Certificate/1` provenance fields from the view.
///
/// The FeatureMatrix domain emits only its certificate; the typed gate rows
/// live in memory and the canonical rows live in `Maintain.FeatureCore` and
/// `LibraryStore::Derived::FeatureGraph`.
pub fn Stamp(
	Input: &super::Derive::Input,

	Matrix: &Matrix,

	Certificate: &mut Hosted::Derivation::Certificate,
) {
	use Hosted::Certificate::{DigestRow, Invariant};

	Hosted::Provenance::Emit::Attach(
		&Hosted::Provenance::Emit::Generator::New(
			"Maintain FeatureMatrix",
			::FeatureMatrix::Contract::Version,
			::FeatureMatrix::Contract::DomainID,
			"cargo run -q -p Maintain -- FeatureMatrix",
		),
		Certificate,
	);

	let mut Inputs: Vec<DigestRow> = Vec::new();

	let Fingerprint_Files = crate::Derivation::SourceInventory::File_Facts::Fingerprint_Files(
		&Input.Root,
		::FeatureMatrix::Contract::FingerprintFiles,
		::FeatureMatrix::Contract::FingerprintDirectories,
	);

	for Relative in Fingerprint_Files {
		Inputs.push(
			crate::Derivation::SourceInventory::File_Facts::Digest_Row(
				&Input.Root,
				Relative.as_str(),
			)
			.unwrap_or_else(|_| {
				crate::Derivation::SourceInventory::File_Facts::Missing_Row(
					Relative.as_str(),
				)
			}),
		);
	}

	Certificate.Inputs = Inputs;

	Certificate.Outputs = Vec::new();

	Certificate.Invariants = Matrix
		.Invariants
		.iter()
		.map(|Each| {
			Invariant {
				ID: Each.ID.clone(),

				Ok: Each.Ok,

				Detail: Each.Detail.clone(),
			}
		})
		.collect();

	let mut Findings: Vec<Hosted::Derivation::Finding> = Vec::new();

	for Each in &Matrix.Gaps {
		let Finding = Hosted::Derivation::Finding::New(
			::FeatureMatrix::Contract::DomainID,
			Hosted::Derivation::Severity::Note,
			"feature-matrix-gap",
			Each.Detail.clone(),
			Some(Each.ID.as_str()),
		);

		if !Findings.contains(&Finding) {
			Findings.push(Finding);
		}
	}

	Certificate.Findings = Findings;

	let mut Metadata = BBTreeMap::new();

	Metadata.insert(
		String::from("OutputSchema"),
		serde_json::Value::String(
			::FeatureMatrix::Contract::Version.to_string(),
		),
	);

	Metadata.insert(
		String::from("Digest"),
		serde_json::Value::String(Matrix.Digest.clone()),
	);

	Metadata.insert(String::from("Ok"), serde_json::Value::Bool(Matrix.Ok()));

	Metadata.insert(
		String::from("Counts"),
		serde_json::to_value(&Matrix.Counts).unwrap_or(serde_json::Value::Null),
	);

	Metadata.insert(
		String::from("Gaps"),
		serde_json::to_value(&Matrix.Gaps).unwrap_or(serde_json::Value::Null),
	);

	Certificate.Metadata = Metadata;

	Hosted::Certificate::Canonicalize(Certificate);
}

/// The canonical `Land.Certificate/1` certificate artifact for one derived
/// view: engine identity (machine, domain, version, base key) plus the same
/// provenance fields `Domain::Provenance` stamps onto `Outcome.Certificate`.
///
/// # Errors
///
/// Returns a message when the input key cannot be computed or the certificate
/// cannot be serialised.
pub fn Certificate_JSON(
	Root: &Path,

	Matrix: &Matrix,
) -> Result<String, String> {
	let Input = super::Derive::Input::New(Root);

	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<super::Derive::Domain>(&Input)
		.map_err(|Why| format!("feature matrix certificate key: {Why}"))?;

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Maintain FeatureMatrix",
		::FeatureMatrix::Contract::Version,
		::FeatureMatrix::Contract::DomainID,
		"cargo run -q -p Maintain -- FeatureMatrix",
	);

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Generator, &Key, &[]);

	Stamp(&Input, Matrix, &mut Certificate);

	Hosted::Provenance::Emit::JSON(&Certificate)
		.map_err(|Cause| format!("feature matrix certificate: {Cause}"))
}
