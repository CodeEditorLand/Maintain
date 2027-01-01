//! # FeatureCoverage::Render: digest, certificate and derived-row publication
//!
//! ## Contract
//!
//! - `Digest_Of(Matrix) -> Result<String, String>`: SHA-256 of the compact JSON
//!   with `Digest` cleared, through `Hosted::Digest::Bytes` (in-memory
//!   determinism only; never written).
//! - `Stamp` / `Certificate_JSON`: canonical `Land.Certificate/1` provenance
//!   keyed by the engine's `Machine::Key_Of::<Domain>`; the certificate is the
//!   only artifact emitted by the `Maintain.FeatureCoverage` domain.
//! - `Publish_To` / `Publish`: project the taxonomy and cells into the
//!   `FeatureArea` and `FeatureCoverage` derived rows through
//!   `FeatureCoverage::Model::Rows` and publish them with
//!   `Store::Derived::Publish::Fn` (never JSON, never a second gap table).
//!
//! ## Limits
//!
//! - Holds the rendering projection only; `Derive` owns classification and
//!   `Validate` owns the invariants.

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::FeatureCoverage::{Contract, Model};

/// SHA-256 of the compact view JSON with `Digest` cleared.
///
/// # Errors
///
/// Returns a message when the view cannot be serialised.
pub fn Digest_Of(Matrix: &Model::Matrix) -> Result<String, String> {
	let mut Copy = Matrix.clone();

	Copy.Digest.clear();

	let Text = serde_json::to_string(&Copy)
		.map_err(|Cause| format!("feature coverage digest: {Cause}"))?;

	Ok(Hosted::Digest::Bytes::Fn(Text.as_bytes()))
}

/// Fill the canonical `Land.Certificate/1` provenance fields from the view.
pub fn Stamp(
	Input: &super::Derive::Input,

	Matrix: &Model::Matrix,

	Certificate: &mut Hosted::Derivation::Certificate,
) {
	use Hosted::Certificate::{DigestRow, Invariant};

	Hosted::Provenance::Emit::Attach(
		&Hosted::Provenance::Emit::Generator::New(
			"Maintain FeatureCoverage",
			Contract::Version,
			Contract::DomainID,
			"cargo run -q -p Maintain -- FeatureCoverage",
		),
		Certificate,
	);

	let Missing = |Path: &str| {
		DigestRow {
			Path: Path.to_string(),

			Kind: String::from("Missing"),

			SHA256: String::new(),

			Bytes: 0,

			Policy: String::new(),
		}
	};

	let mut Inputs: Vec<DigestRow> = Vec::new();

	for Relative in Contract::FingerprintFiles {
		Inputs.push(
			DigestRow::From_File(&Input.Root, Relative)
				.unwrap_or_else(|_| Missing(Relative)),
		);
	}

	for Relative in Contract::FingerprintDirectories {
		let Files = crate::FeatureCore::Contract::Directory_Files(
			&Input.Root,
			Relative,
		)
		.unwrap_or_default();

		for File in Files {
			Inputs.push(
				DigestRow::From_File(&Input.Root, &File)
					.unwrap_or_else(|_| Missing(&File)),
			);
		}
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
			Contract::DomainID,
			Hosted::Derivation::Severity::Note,
			"feature-coverage-gap",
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
		serde_json::Value::String(Contract::Version.to_string()),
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
/// view.
///
/// # Errors
///
/// Returns a message when the input key cannot be computed or the certificate
/// cannot be serialised.
pub fn Certificate_JSON(
	Root: &Path,

	Matrix: &Model::Matrix,
) -> Result<String, String> {
	let Input = super::Derive::Input::New(Root);

	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<super::Derive::Domain>(&Input)
		.map_err(|Why| format!("feature coverage certificate key: {Why}"))?;

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Maintain FeatureCoverage",
		Contract::Version,
		Contract::DomainID,
		"cargo run -q -p Maintain -- FeatureCoverage",
	);

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Generator, &Key, &[]);

	Stamp(&Input, Matrix, &mut Certificate);

	Hosted::Provenance::Emit::JSON(&Certificate)
		.map_err(|Cause| format!("feature coverage certificate: {Cause}"))
}

/// Publish the taxonomy and coverage rows to an explicit store path.
///
/// # Errors
///
/// Returns the store error when row validation, encoding or the redb
/// transaction fails.
pub fn Publish_To(
	Store_Path: &Path,

	Matrix: &Model::Matrix,
) -> Result<usize, String> {
	let Rows = Model::Rows(Matrix);

	Store::Derived::Publish::Fn(Store_Path, &Rows)
}

/// Derive the view and publish its `FeatureArea`/`FeatureCoverage` rows to
/// `<Root>/Target/Knowledge.redb`.
///
/// # Errors
///
/// Returns the derivation or store error.
pub fn Publish(Root: &Path) -> Result<usize, String> {
	let Matrix = super::Derive::Fn(Root)?;

	let Rows = Publish_To(
		&Root.join(Common::Profile::Layout::Build::StoreFile::Const),
		&Matrix,
	)?;

	let _ = Hosted::Scan::Cache::Collect_After_Write(Root);

	Ok(Rows)
}
