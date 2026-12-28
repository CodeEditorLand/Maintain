//! # FeatureMatrix::Matrix: the typed feature x capability x knowledge matrix
//!
//! ## Contract
//!
//! - `Matrix`: the serializable output of the derivation: per-profile feature
//!   and capability rows, per-feature selection rows, per-capability rows, the
//!   VS Code knowledge counts, the structural invariants, the non-fatal gaps,
//!   the summary counts and the content digest.
//! - `Digest_Of`: SHA-256 of the compact JSON with `Digest` cleared, through
//!   the shared `Hosted::Digest::Bytes`.
//! - `JSON`: deterministic pretty JSON artifact of the matrix.
//! - `Stamp`: fills the canonical `Land.Certificate/1` provenance fields
//!   (`Generator`, `Regen`, `Policy`, `Inputs`, `Outputs`, `Invariants`,
//!   `Metadata`) from the typed matrix; shared by `Domain::Provenance` and the
//!   rendered `Certificate.json` so the engine certificate and the committed
//!   artifact are one document.
//! - `Certificate_JSON(Root, Matrix)`: deterministic canonical certificate
//!   document (`Hosted::Certificate::JSON`) keyed by the engine's
//!   `Machine::Key_Of::<Domain>`; no legacy `feature-matrix` certificate shape
//!   remains.
//!
//! ## Limits
//!
//! - Holds data only; `Derive` owns reading and joining, `Validate` owns the
//!   invariant and gap decisions.

use std::{collections::BTreeMap, path::Path};

use serde::{Deserialize, Serialize};

/// One profile's feature, capability and knowledge slice.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProfileRow {
	pub Name:String,

	pub Base:String,

	pub Preset:String,

	pub Shell:String,

	pub Workbench:String,

	pub ExtensionHost:String,

	pub Transport:String,

	pub LandRoute:String,

	pub Variant:String,

	pub Product:String,

	pub Flavor:String,

	pub CargoProfile:String,

	pub Reactor:bool,

	pub DevLog:bool,

	pub Icon:String,

	pub Features:Vec<String>,

	pub RouteFeatures:Vec<String>,

	pub DerivedFeatures:Vec<String>,

	pub Tiers:BTreeMap<String, String>,

	pub Shim:String,

	pub ReachableSides:Vec<String>,

	pub Knowledge:SliceRow,
}

/// Knowledge rows in scope for one profile's reachable sides.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SliceRow {
	pub Services:usize,

	pub Channels:usize,

	pub Commands:usize,
}

/// One Mountain Cargo feature and the profiles/code that select it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FeatureRow {
	pub Crate:String,

	pub Name:String,

	pub Definition:Vec<String>,

	pub CfgRefs:usize,

	pub SelectedBy:Vec<String>,

	pub SelectedCount:usize,

	pub DefaultMember:bool,

	pub UmbrellaMember:bool,

	pub Category:String,
}

/// One tier capability: allowed values, profile usage, define and feature rows.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CapabilityRow {
	pub Name:String,

	pub Default:String,

	pub Values:Vec<String>,

	pub ProfilesNonDefault:Vec<String>,

	pub Defines:Vec<String>,

	pub CargoFeatures:Vec<String>,
}

/// The VS Code knowledge counts the matrix publishes.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct KnowledgeRow {
	pub Counts:BTreeMap<String, usize>,

	pub ServicesBySide:BTreeMap<String, usize>,

	pub ChannelsBySide:BTreeMap<String, usize>,

	pub CommandsBySide:BTreeMap<String, usize>,
}

/// One structural invariant that must hold.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct InvariantRow {
	pub ID:String,

	pub Ok:bool,

	pub Detail:String,
}

/// One non-fatal gap or follow-up the matrix reports.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GapRow {
	pub ID:String,

	pub Detail:String,
}

/// Summary counts of the matrix.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CountsRow {
	pub Profiles:usize,

	pub Features:usize,

	pub FeaturesSelected:usize,

	pub FeaturesOptIn:usize,

	pub Capabilities:usize,

	pub KnowledgeRows:usize,
}

/// The complete feature/build-flag x VS Code knowledge matrix.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Matrix {
	pub Version:String,

	pub Domain:String,

	pub Profiles:Vec<ProfileRow>,

	pub Features:Vec<FeatureRow>,

	pub Capabilities:Vec<CapabilityRow>,

	pub Knowledge:KnowledgeRow,

	pub Invariants:Vec<InvariantRow>,

	pub Gaps:Vec<GapRow>,

	pub Counts:CountsRow,

	pub Digest:String,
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
pub fn Digest_Of(Matrix:&Matrix) -> Result<String, String> {
	let mut Copy = Matrix.clone();

	Copy.Digest.clear();

	let Text = serde_json::to_string(&Copy)
		.map_err(|Cause| format!("feature matrix digest: {Cause}"))?;

	Ok(Hosted::Digest::Bytes::Fn(Text.as_bytes()))
}

/// Pretty JSON of the matrix, newline-terminated.
///
/// # Errors
///
/// Returns a message when the matrix cannot be serialised.
pub fn JSON(Matrix:&Matrix) -> Result<String, String> {
	let Text = serde_json::to_string_pretty(Matrix)
		.map_err(|Cause| format!("feature matrix json: {Cause}"))?;

	Ok(format!("{Text}\n"))
}

/// Fill the canonical `Land.Certificate/1` provenance fields from the typed
/// matrix.
///
/// `Inputs` records every fingerprint file (including the expanded fingerprint
/// directories) as one `File`/`Missing` digest row, `Outputs` records the
/// rendered `FeatureMatrix.json` (never the certificate itself), `Invariants`
/// mirrors the typed matrix invariants, and `Metadata` carries the matrix
/// digest, summary counts, gaps and output schema.
pub fn Stamp(
	Input:&super::Derive::Input,

	Matrix:&Matrix,

	Certificate:&mut Hosted::Derivation::Certificate,
) {
	use Hosted::Certificate::{DigestRow, Invariant};

	Certificate.Generator = String::from("Maintain FeatureMatrix");

	Certificate.Regen =
		String::from("cargo run -q -p Maintain -- FeatureMatrix");

	Certificate.Policy = String::from("CheckedIn");

	let Missing = |Path:&str| {
		DigestRow {
			Path:Path.to_string(),

			Kind:String::from("Missing"),

			SHA256:String::new(),

			Bytes:0,

			Policy:String::new(),
		}
	};

	let mut Inputs:Vec<DigestRow> = Vec::new();

	for Relative in super::Contract::FingerprintFiles {
		Inputs.push(
			DigestRow::From_File(&Input.Root, Relative)
				.unwrap_or_else(|_| Missing(Relative)),
		);
	}

	for Relative in super::Contract::FingerprintDirectories {
		let Files = super::Contract::Directory_Files(&Input.Root, Relative)
			.unwrap_or_default();

		for File in Files {
			Inputs.push(
				DigestRow::From_File(&Input.Root, &File)
					.unwrap_or_else(|_| Missing(&File)),
			);
		}
	}

	Certificate.Inputs = Inputs;

	Certificate.Outputs = match JSON(Matrix) {
		Ok(Text) => {
			vec![
				DigestRow::From_Text(
					&format!(
						"{}/FeatureMatrix.json",
						super::Contract::ArtifactDirectory
					),
					&Text,
				)
				.With_Policy("CheckedIn"),
			]
		},

		Err(_) => Vec::new(),
	};

	Certificate.Invariants = Matrix
		.Invariants
		.iter()
		.map(|Each| {
			Invariant {
				ID:Each.ID.clone(),

				Ok:Each.Ok,

				Detail:Each.Detail.clone(),
			}
		})
		.collect();

	// Gaps are non-fatal diagnostics: record them as `Note` findings with the
	// same shape `Domain::Derive` reports through `Context::Finding`, so the
	// rendered certificate equals `Outcome.Certificate`.
	let mut Findings:Vec<Hosted::Derivation::Finding> = Vec::new();

	for Each in &Matrix.Gaps {
		let Finding = Hosted::Derivation::Finding::New(
			super::Contract::DomainID,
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

	let mut Metadata = BTreeMap::new();

	Metadata.insert(
		String::from("OutputSchema"),
		serde_json::Value::String(super::Contract::Version.to_string()),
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
}

/// The canonical `Land.Certificate/1` certificate artifact for one derived
/// matrix: engine identity (machine, domain, version, base key) plus the same
/// provenance fields `Domain::Provenance` stamps onto `Outcome.Certificate`.
///
/// # Errors
///
/// Returns a message when the input key cannot be computed or the certificate
/// cannot be serialised.
pub fn Certificate_JSON(Root:&Path, Matrix:&Matrix) -> Result<String, String> {
	let Input = super::Derive::Input::New(Root);

	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<super::Derive::Domain>(&Input)
		.map_err(|Why| format!("feature matrix certificate key: {Why}"))?;

	let mut Certificate = Hosted::Derivation::Certificate {
		Schema:Hosted::Certificate::Schema.to_string(),

		Machine:Hosted::Derivation::MachineVersion.to_string(),

		Domain:super::Contract::DomainID.to_string(),

		Generator:String::new(),

		Version:super::Contract::Version.to_string(),

		Input:Key.clone(),

		Key,

		Dependencies:Vec::new(),

		Stages:Vec::new(),

		Inputs:Vec::new(),

		Outputs:Vec::new(),

		Findings:Vec::new(),

		Invariants:Vec::new(),

		Regen:String::new(),

		Policy:String::new(),

		Metadata:BTreeMap::new(),
	};

	Stamp(&Input, Matrix, &mut Certificate);

	Hosted::Certificate::JSON(&Certificate)
		.map_err(|Cause| format!("feature matrix certificate: {Cause}"))
}
