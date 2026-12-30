//! # Provenance::Check: stale, drifted, missing and metadata findings with exact regeneration steps
//!
//! ## Contract
//!
//! - `Finding`: one named provenance problem: `ID`, typed `Kind`, `Path`,
//!   `Detail` and the exact `Regen` command for the owning row.
//! - `Kind`: the closed typed classification of every provenance finding
//!   (stale, drifted, missing, extra, unknown, invalid, metadata, header and
//!   coverage). `Hosted::Certificate::Problem.Code` values are mapped through
//!   `Kind::From_Problem_Code`; an unlisted domain finding code stays
//!   `Kind::DomainFinding` and keeps its original code in `Detail`.
//! - `Coverage`: every non-retired ledger row is classified as
//!   certificate-covered, gate-covered or directive-only; a row that emits
//!   outputs with neither a canonical certificate nor a named gate is a
//!   `MissingCoverage` finding.
//! - `Fn(Root) -> Result<Vec<Finding>, String>`: validate every generator and
//!   artifact row's provenance columns, policy consistency, source and
//!   certificate; compare the recorded manifest entry set and metadata with the
//!   ledger; recompute every recorded input/output digest; check the producer
//!   banner of every checked-in code/Markdown output.
//! - `Fn_From(Root, &Ledger)` and `Coverage_From(Root, &Ledger)`: the same
//!   checks over an explicit typed ledger view (`Registry::Ledger::Struct`).
//! - `Fn_With(Root, Snapshot)` and `Fn_From_With(Root, &Ledger, Snapshot)`
//!   accept one caller-owned `Store::Derived::Read::Snapshot` so a caller that
//!   also reads the stored manifest shares one verified read transaction; `Fn`
//!   and `Fn_From` open one snapshot per call.
//! - Declared inputs are compared through `Digest::Clean`, the same
//!   canonicalizer `Digest::Input` uses when recording manifest paths, so a
//!   parenthetical ledger annotation such as `Target/Knowledge.redb (Editor
//!   plan)` stays metadata and matches the recorded `Target/Knowledge.redb` row
//!   instead of producing a missing/extra pair.
//! - `MUST` report every finding in deterministic `(ID, Kind, Path)` order and
//!   never stop at the first one.
//! - `MUST NOT` write; a missing manifest is the finding `MissingManifest`, not
//!   an error.
//!
//! ## Limits
//!
//! - Digest comparison proves drift since the manifest was written, not that a
//!   generator's semantic invariants hold; those stay with its own check.

use std::{collections::BTreeMap, path::Path};

/// Typed classification of one provenance finding.
#[derive(
	Clone,
	Debug,
	PartialEq,
	Eq,
	PartialOrd,
	Ord,
	Hash,
	serde::Serialize,
	serde::Deserialize,
)]
pub enum Kind {
	/// A recorded input digest differs from the current bytes.
	StaleInput,

	/// A declared input is missing or was recorded as missing.
	MissingInput,

	/// A recorded input row could not be read.
	UnreadableInput,

	/// A recorded output digest differs from the current bytes.
	DriftedOutput,

	/// A declared output is missing or was recorded as missing.
	MissingOutput,

	/// A recorded output row could not be read.
	UnreadableOutput,

	/// A generated output does not carry the producer banner.
	HeaderMismatch,

	/// Ledger and manifest metadata disagree.
	MetadataDrift,

	/// A required provenance column is empty.
	MetadataMissing,

	/// A provenance column or policy is invalid.
	MetadataInvalid,

	/// The row declares a certificate path that is absent.
	CertificateMissing,

	/// The certificate document cannot be parsed or is malformed.
	CertificateInvalid,

	/// The certificate names a different generator than the ledger row.
	CertificateGenerator,

	/// The certificate schema disagrees with the ledger row schema.
	CertificateSchema,

	/// The row declares a certificate that is not one of its outputs.
	CertificateNotDeclared,

	/// A row emits outputs with neither a certificate nor a gate.
	MissingCoverage,

	/// A ledger row id is declared twice.
	DuplicateID,

	/// The derived provenance manifest is absent.
	MissingManifest,

	/// The manifest schema tag is not `Land.Provenance/1`.
	ManifestSchema,

	/// The stored manifest rows differ from a fresh derivation.
	ManifestStale,

	/// A manifest entry is recorded twice.
	DuplicateEntry,

	/// A manifest entry has no ledger row.
	UnknownEntry,

	/// A ledger row has no manifest entry.
	MissingEntry,

	/// A declared input has no recorded digest.
	ManifestInputMissing,

	/// The manifest records an input the ledger no longer declares.
	ManifestInputExtra,

	/// A declared output has no recorded digest.
	ManifestOutputMissing,

	/// The manifest records an output the ledger no longer declares.
	ManifestOutputExtra,

	/// The certificate schema tag is not `Land.Certificate/1`.
	Schema,

	/// The certificate machine version is not the current engine version.
	MachineVersion,

	/// A certificate or row policy is outside the closed vocabulary.
	InvalidPolicy,

	/// A certificate key is not one lowercase SHA-256 hex digest.
	InvalidKey,

	/// Certificate dependencies are not sorted and unique.
	DependenciesOrder,

	/// A dependency row has an empty domain or version.
	DependencyIdentity,

	/// The certificate key is not the fold of its input and dependencies.
	KeyMismatch,

	/// A certificate digest row has no path.
	EmptyPath,

	/// A certificate digest section records the same path twice.
	DuplicateRow,

	/// A certificate digest row has an unknown kind.
	InvalidKind,

	/// A certificate digest row has a malformed digest or byte count.
	InvalidDigest,

	/// A certificate stage row has an empty name.
	StageName,

	/// A certificate stage key is not canonical.
	StageKey,

	/// A certificate stage digest is not canonical.
	StageDigest,

	/// A certificate invariant row has an empty id.
	InvariantID,

	/// A recorded certificate invariant does not hold.
	InvariantFailed,

	/// The authoritative generator name is empty.
	GeneratorAuthority,

	/// The certificate generator differs from the authoritative generator.
	GeneratorMismatch,

	/// The certificate domain differs from the authoritative domain.
	DomainMismatch,

	/// An error-severity domain finding carried its own code; `Detail` keeps
	/// that code as `[Code] Message`.
	DomainFinding,
}

impl Kind {
	/// The stable wire spelling of this finding kind.
	pub fn As_Str(&self) -> &'static str {
		match self {
			Kind::StaleInput => "StaleInput",
			Kind::MissingInput => "MissingInput",
			Kind::UnreadableInput => "UnreadableInput",
			Kind::DriftedOutput => "DriftedOutput",
			Kind::MissingOutput => "MissingOutput",
			Kind::UnreadableOutput => "UnreadableOutput",
			Kind::HeaderMismatch => "HeaderMismatch",
			Kind::MetadataDrift => "MetadataDrift",
			Kind::MetadataMissing => "MetadataMissing",
			Kind::MetadataInvalid => "MetadataInvalid",
			Kind::CertificateMissing => "CertificateMissing",
			Kind::CertificateInvalid => "CertificateInvalid",
			Kind::CertificateGenerator => "CertificateGenerator",
			Kind::CertificateSchema => "CertificateSchema",
			Kind::CertificateNotDeclared => "CertificateNotDeclared",
			Kind::MissingCoverage => "MissingCoverage",
			Kind::DuplicateID => "DuplicateID",
			Kind::MissingManifest => "MissingManifest",
			Kind::ManifestSchema => "ManifestSchema",
			Kind::ManifestStale => "ManifestStale",
			Kind::DuplicateEntry => "DuplicateEntry",
			Kind::UnknownEntry => "UnknownEntry",
			Kind::MissingEntry => "MissingEntry",
			Kind::ManifestInputMissing => "ManifestInputMissing",
			Kind::ManifestInputExtra => "ManifestInputExtra",
			Kind::ManifestOutputMissing => "ManifestOutputMissing",
			Kind::ManifestOutputExtra => "ManifestOutputExtra",
			Kind::Schema => "Schema",
			Kind::MachineVersion => "MachineVersion",
			Kind::InvalidPolicy => "InvalidPolicy",
			Kind::InvalidKey => "InvalidKey",
			Kind::DependenciesOrder => "DependenciesOrder",
			Kind::DependencyIdentity => "DependencyIdentity",
			Kind::KeyMismatch => "KeyMismatch",
			Kind::EmptyPath => "EmptyPath",
			Kind::DuplicateRow => "DuplicateRow",
			Kind::InvalidKind => "InvalidKind",
			Kind::InvalidDigest => "InvalidDigest",
			Kind::StageName => "StageName",
			Kind::StageKey => "StageKey",
			Kind::StageDigest => "StageDigest",
			Kind::InvariantID => "InvariantID",
			Kind::InvariantFailed => "InvariantFailed",
			Kind::GeneratorAuthority => "GeneratorAuthority",
			Kind::GeneratorMismatch => "GeneratorMismatch",
			Kind::DomainMismatch => "DomainMismatch",
			Kind::DomainFinding => "DomainFinding",
		}
	}

	/// Classify one `Hosted::Certificate::Problem.Code`. A code outside the
	/// canonical certificate vocabulary is a `DomainFinding`.
	pub fn From_Problem_Code(Code:&str) -> Self {
		match Code {
			"StaleInput" => Kind::StaleInput,
			"MissingInput" => Kind::MissingInput,
			"UnreadableInput" => Kind::UnreadableInput,
			"DriftedOutput" => Kind::DriftedOutput,
			"MissingOutput" => Kind::MissingOutput,
			"UnreadableOutput" => Kind::UnreadableOutput,
			"Schema" => Kind::Schema,
			"MachineVersion" => Kind::MachineVersion,
			"InvalidPolicy" => Kind::InvalidPolicy,
			"InvalidKey" => Kind::InvalidKey,
			"DependenciesOrder" => Kind::DependenciesOrder,
			"DependencyIdentity" => Kind::DependencyIdentity,
			"KeyMismatch" => Kind::KeyMismatch,
			"EmptyPath" => Kind::EmptyPath,
			"DuplicateRow" => Kind::DuplicateRow,
			"InvalidKind" => Kind::InvalidKind,
			"InvalidDigest" => Kind::InvalidDigest,
			"StageName" => Kind::StageName,
			"StageKey" => Kind::StageKey,
			"StageDigest" => Kind::StageDigest,
			"InvariantID" => Kind::InvariantID,
			"InvariantFailed" => Kind::InvariantFailed,
			"GeneratorAuthority" => Kind::GeneratorAuthority,
			"GeneratorMismatch" => Kind::GeneratorMismatch,
			"DomainMismatch" => Kind::DomainMismatch,
			_ => Kind::DomainFinding,
		}
	}
}

impl std::fmt::Display for Kind {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(self.As_Str())
	}
}

/// One provenance finding with its exact regeneration step.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Finding {
	/// Owning ledger row id, or `Manifest` for a manifest-level finding.
	pub ID:String,

	/// Typed finding classification.
	pub Kind:Kind,

	/// Repository-relative path the finding names, or empty.
	pub Path:String,

	/// Human-readable detail with recorded and current values.
	pub Detail:String,

	/// Exact regeneration command for the owning row.
	pub Regen:String,
}

fn Finding(
	ID:&str,

	Kind:Kind,

	Path:&str,

	Detail:String,

	Regen:&str,
) -> Finding {
	Finding {
		ID:ID.to_string(),

		Kind,

		Path:Path.to_string(),

		Detail,

		Regen:Regen.to_string(),
	}
}

struct Spec {
	ID:String,

	Producer:String,

	Version:String,

	Schema:String,

	Certificate:String,

	Regen:String,

	Policy:String,

	Certificate_Policy:String,

	Gate:String,

	Inputs:Vec<String>,

	Outputs:Vec<String>,
}

/// Minimal typed header read when a declared certificate is not a canonical
/// `Land.Certificate/1` document: a legacy domain certificate still declares
/// its own schema or version, and a mismatch against the ledger row schema is
/// reported as `CertificateSchema` instead of a generic parse error.
#[derive(serde::Deserialize)]
struct Schema_Probe {
	#[serde(default)]
	Schema:String,

	#[serde(default)]
	Version:String,
}

fn Show(SHA:&str) -> &str {
	match SHA.is_empty() {
		true => "-",

		false => SHA,
	}
}

fn Validate_Metadata(
	Root:&Path,

	Row:&Spec,

	Source:&str,

	Findings:&mut Vec<Finding>,

	Snapshot:Option<&Store::Derived::Read::Snapshot::Type>,
) {
	let Regen = match Row.Regen.is_empty() {
		true => ::Generator::Provenance::Contract::Regen_Command,

		false => Row.Regen.as_str(),
	};

	for (Field, Value) in [
		("ID", &Row.ID),
		("Producer", &Row.Producer),
		("Version", &Row.Version),
		("Schema", &Row.Schema),
		("Regen", &Row.Regen),
		("Policy", &Row.Policy),
	] {
		if Value.is_empty() {
			Findings.push(Finding(
				&Row.ID,
				Kind::MetadataMissing,
				"",
				format!("{Field} is empty"),
				Regen,
			));
		}
	}

	if !Row.Policy.is_empty()
		&& !::Generator::Provenance::Contract::Policy_Allowed(&Row.Policy)
	{
		Findings.push(Finding(
			&Row.ID,
			Kind::MetadataInvalid,
			"",
			format!(
				"Policy `{}` is not CheckedIn, BuildOnly, Mixed or \
				 DirectiveOnly",
				Row.Policy
			),
			Regen,
		));
	} else if !Row.Policy.is_empty() {
		let Expected =
			::Generator::Provenance::Contract::Expected_Policy(&Row.Outputs);

		if Expected != Row.Policy {
			Findings.push(Finding(
				&Row.ID,
				Kind::MetadataInvalid,
				"",
				format!(
					"Policy `{}` does not match the declared outputs \
					 (expected `{Expected}`)",
					Row.Policy
				),
				Regen,
			));
		}
	}

	let Expected_Coverage =
		::Generator::Provenance::Contract::Expected_Certificate_Policy(
			&Row.Outputs,
			&Row.Certificate,
			&Row.Gate,
		);

	if Expected_Coverage.is_empty() {
		// The MissingCoverage check below owns rows with outputs and neither a
		// certificate nor a gate.
	} else if !::Generator::Provenance::Contract::Certificate_Policy_Allowed(
		&Row.Certificate_Policy,
	) {
		Findings.push(Finding(
			&Row.ID,
			Kind::InvalidPolicy,
			"",
			format!(
				"CertificatePolicy `{}` is not Canonical, GateOnly or \
				 DirectiveOnly",
				Row.Certificate_Policy
			),
			Regen,
		));
	} else if Row.Certificate_Policy != Expected_Coverage {
		Findings.push(Finding(
			&Row.ID,
			Kind::InvalidPolicy,
			"",
			format!(
				"CertificatePolicy `{}` does not match the declared outputs, \
				 certificate and gate (expected `{Expected_Coverage}`)",
				Row.Certificate_Policy
			),
			Regen,
		));
	}

	if !Source.is_empty() && !Root.join(Source).is_file() {
		Findings.push(Finding(
			&Row.ID,
			Kind::MetadataInvalid,
			Source,
			format!("generator source `{Source}` is missing"),
			Regen,
		));
	}

	if Row.Inputs.is_empty() {
		Findings.push(Finding(
			&Row.ID,
			Kind::MetadataMissing,
			"",
			String::from("no Inputs declared"),
			Regen,
		));
	}

	// Coverage policy: a row that emits outputs is covered either by a
	// canonical certificate or by the named gate/validator that owns its
	// semantic freshness. A row with outputs and neither is uncovered.
	if !Row.Outputs.is_empty()
		&& Row.Certificate.is_empty()
		&& Row.Gate.is_empty()
	{
		Findings.push(Finding(
			&Row.ID,
			Kind::MissingCoverage,
			"",
			String::from(
				"row emits outputs with neither a canonical certificate nor a \
				 named gate",
			),
			Regen,
		));
	}

	if !Row.Certificate.is_empty()
		&& !Row.Outputs.iter().any(|Each| Each == &Row.Certificate)
	{
		Findings.push(Finding(
			&Row.ID,
			Kind::CertificateNotDeclared,
			&Row.Certificate,
			format!(
				"certificate `{}` is not one of the row's declared outputs",
				Row.Certificate
			),
			Regen,
		));
	}

	if !Row.Certificate.is_empty() {
		let At = Root.join(&Row.Certificate);

		match std::fs::read_to_string(&At) {
			Err(Why) => {
				Findings.push(Finding(
					&Row.ID,
					Kind::CertificateMissing,
					&Row.Certificate,
					format!("certificate `{}`: {Why}", Row.Certificate),
					Regen,
				))
			},

			Ok(Text) => {
				match Hosted::Certificate::Parse(&Text) {
					Ok(Cert) => {
						if Cert.Schema == Hosted::Certificate::Schema {
							if !Cert.Generator.is_empty() {
								if let Some(Problem) =
									Hosted::Certificate::Check_Generator(
										&Cert,
										&Row.Producer,
									) {
									Findings.push(Finding(
										&Row.ID,
										Kind::CertificateGenerator,
										&Row.Certificate,
										Problem.Detail,
										Regen,
									));
								}
							}

							for Problem in Hosted::Certificate::Verify(&Cert)
								.into_iter()
								.chain(::Generator::Provenance::Digest::Fresh_Certificate_With(
									&Cert, Root, Snapshot,
								)) {
								let Problem_Regen =
									match Problem.Regen.is_empty() {
										true => Regen.to_string(),

										false => Problem.Regen,
									};

								let Finding_Kind =
									Kind::From_Problem_Code(&Problem.Code);

								let Detail = match Finding_Kind {
									Kind::DomainFinding => {
										format!(
											"[{}] {}",

											Problem.Code, Problem.Detail
										)
									},

									_ => Problem.Detail,
								};

								Findings.push(Finding {
									ID:Row.ID.clone(),
									Kind:Finding_Kind,
									Path:Problem.Path,
									Detail,
									Regen:Problem_Regen,
								});
							}
						} else {
							let Declared = match Cert.Schema.is_empty() {
								true => Cert.Version.clone(),

								false => Cert.Schema.clone(),
							};

							if !Declared.is_empty() && Declared != Row.Schema {
								Findings.push(Finding(
									&Row.ID,
									Kind::CertificateSchema,
									&Row.Certificate,
									format!(
										"certificate schema `{Declared}` \
										 differs from row Schema `{}`",
										Row.Schema
									),
									Regen,
								));
							}
						}
					},

					Err(Why) => {
						match serde_json::from_str::<Schema_Probe>(&Text) {
							Ok(Probe) => {
								let Declared = match Probe.Schema.is_empty() {
									true => Probe.Version,

									false => Probe.Schema,
								};

								if !Declared.is_empty()
									&& Declared != Row.Schema
								{
									Findings.push(Finding(
										&Row.ID,
										Kind::CertificateSchema,
										&Row.Certificate,
										format!(
											"certificate schema `{Declared}` \
											 differs from row Schema `{}`",
											Row.Schema
										),
										Regen,
									));
								} else {
									Findings.push(Finding(
										&Row.ID,
										Kind::CertificateInvalid,
										&Row.Certificate,
										format!(
											"certificate `{}`: {Why}",
											Row.Certificate
										),
										Regen,
									));
								}
							},

							Err(_) => {
								Findings.push(Finding(
									&Row.ID,
									Kind::CertificateInvalid,
									&Row.Certificate,
									format!(
										"certificate `{}`: {Why}",
										Row.Certificate
									),
									Regen,
								));
							},
						}
					},
				}
			},
		}
	}
}

/// Verify every provenance row and digest; return all findings.
pub fn Fn(Root:&Path) -> Result<Vec<Finding>, String> {
	Fn_From(Root, &crate::Registry::Ledger::Fn())
}

/// Verify every provenance row and digest over an explicit ledger view.
pub fn Fn_From(
	Root:&Path,

	Ledger:&crate::Registry::Ledger::Struct,
) -> Result<Vec<Finding>, String> {
	let Snapshot = ::Generator::Provenance::Digest::Open_Derived_Snapshot(Root);

	Fn_From_With(Root, Ledger, Snapshot.as_ref())
}

/// Verify every provenance row and digest through one caller-owned derived
/// read snapshot.
pub fn Fn_With(
	Root:&Path,

	Snapshot:Option<&Store::Derived::Read::Snapshot::Type>,
) -> Result<Vec<Finding>, String> {
	Fn_From_With(Root, &crate::Registry::Ledger::Fn(), Snapshot)
}

/// Verify every provenance row and digest over an explicit ledger view and
/// one caller-owned derived read snapshot.
pub fn Fn_From_With(
	Root:&Path,

	Ledger:&crate::Registry::Ledger::Struct,

	Snapshot:Option<&Store::Derived::Read::Snapshot::Type>,
) -> Result<Vec<Finding>, String> {
	let mut Findings:Vec<Finding> = Vec::new();

	let mut Specs:Vec<Spec> = Vec::new();

	let mut Seen_IDs:BTreeMap<String, ()> = BTreeMap::new();

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		if Seen_IDs.insert(Row.ID.clone(), ()).is_some() {
			Findings.push(Finding(
				&Row.ID,
				Kind::DuplicateID,
				"",
				String::from("generator id is declared twice"),
				&Row.Regen,
			));
		}

		let Spec = Spec {
			ID:Row.ID.clone(),

			Producer:Row.Producer.clone(),

			Version:Row.Version.clone(),

			Schema:Row.Schema.clone(),

			Certificate:Row.Certificate.clone(),

			Regen:Row.Regen.clone(),

			Policy:Row.Policy.clone(),

			Certificate_Policy:Row.CertificatePolicy.clone(),

			Gate:Row.Gate.clone(),

			Inputs:Row.Inputs.clone(),

			Outputs:Row.Outputs.clone(),
		};

		Validate_Metadata(Root, &Spec, &Row.Source, &mut Findings, Snapshot);

		Specs.push(Spec);
	}

	for Row in &Ledger.Artifacts {
		if Seen_IDs.insert(Row.ID.clone(), ()).is_some() {
			Findings.push(Finding(
				&Row.ID,
				Kind::DuplicateID,
				"",
				String::from("artifact id is declared twice"),
				&Row.Regen,
			));
		}

		let Spec = Spec {
			ID:Row.ID.clone(),

			Producer:Row.Producer.clone(),

			Version:Row.Version.clone(),

			Schema:Row.Schema.clone(),

			Certificate:Row.Certificate.clone(),

			Regen:Row.Regen.clone(),

			Policy:Row.Policy.clone(),

			Certificate_Policy:Row.CertificatePolicy.clone(),

			Gate:Row.Gate.clone(),

			Inputs:Row.Inputs.clone(),

			Outputs:Row.Outputs.clone(),
		};

		Validate_Metadata(Root, &Spec, &Row.Source, &mut Findings, Snapshot);

		Specs.push(Spec);
	}

	let Manifest = match super::Manifest::Read_With(Root, Snapshot) {
		Ok(Manifest) => Manifest,

		Err(Why) => {
			Findings.push(Finding(
				"Manifest",
				Kind::MissingManifest,
				::Generator::Provenance::Contract::Manifest_Relative,
				Why,
				::Generator::Provenance::Contract::Regen_Command,
			));

			Findings.sort_by(|A, B| {
				(&A.ID, &A.Kind, &A.Path).cmp(&(&B.ID, &B.Kind, &B.Path))
			});

			return Ok(Findings);
		},
	};

	if Manifest.Schema != ::Generator::Provenance::Contract::Manifest_Schema {
		Findings.push(Finding(
			"Manifest",
			Kind::ManifestSchema,
			::Generator::Provenance::Contract::Manifest_Relative,
			format!(
				"schema `{}` is not `{}`",
				Manifest.Schema,
				::Generator::Provenance::Contract::Manifest_Schema
			),
			::Generator::Provenance::Contract::Regen_Command,
		));
	}

	let mut Recorded:BTreeMap<
		String,
		&::Generator::Provenance::Model::Entry::Struct,
	> = BTreeMap::new();

	for Entry in Manifest.Generators.iter().chain(Manifest.Artifacts.iter()) {
		if Recorded.insert(Entry.ID.clone(), Entry).is_some() {
			Findings.push(Finding(
				&Entry.ID,
				Kind::DuplicateEntry,
				"",
				String::from("manifest records this id twice"),
				&Entry.Regen,
			));
		}
	}

	let Declared_IDs:BTreeMap<String, ()> =
		Specs.iter().map(|Each| (Each.ID.clone(), ())).collect();

	for (ID, Entry) in &Recorded {
		if !Declared_IDs.contains_key(ID) {
			Findings.push(Finding(
				ID,
				Kind::UnknownEntry,
				"",
				String::from("manifest entry has no ledger row"),
				&Entry.Regen,
			));
		}
	}

	for Spec in &Specs {
		let Regen = match Spec.Regen.is_empty() {
			true => ::Generator::Provenance::Contract::Regen_Command,

			false => Spec.Regen.as_str(),
		};

		let Some(Entry) = Recorded.get(&Spec.ID) else {
			Findings.push(Finding(
				&Spec.ID,
				Kind::MissingEntry,
				"",
				String::from("no provenance record; regenerate the manifest"),
				Regen,
			));

			continue;
		};

		for (Field, Ledger_Value, Recorded_Value) in [
			("Producer", &Spec.Producer, &Entry.Producer),
			("Version", &Spec.Version, &Entry.Version),
			("Schema", &Spec.Schema, &Entry.Schema),
			("Regen", &Spec.Regen, &Entry.Regen),
			("Policy", &Spec.Policy, &Entry.Policy),
			("Certificate", &Spec.Certificate, &Entry.Certificate),
		] {
			if Ledger_Value != Recorded_Value {
				Findings.push(Finding(
					&Spec.ID,
					Kind::MetadataDrift,
					"",
					format!(
						"{Field}: ledger `{Ledger_Value}` differs from \
						 manifest `{Recorded_Value}`"
					),
					Regen,
				));
			}
		}

		// The manifest projects the canonical certificate's Deriver identity;
		// it must still equal the certificate currently on disk.
		if !Spec.Certificate.is_empty() {
			if let Ok(Cert) = Hosted::Certificate::Read(Root, &Spec.Certificate)
			{
				for (Field, Certificate_Value, Recorded_Value) in [
					("Machine", &Cert.Machine, &Entry.Machine),
					("Domain", &Cert.Domain, &Entry.Domain),
					("Input", &Cert.Input.0, &Entry.Input),
					("Key", &Cert.Key.0, &Entry.Key),
				] {
					if Certificate_Value != Recorded_Value {
						Findings.push(Finding(
							&Spec.ID,
							Kind::MetadataDrift,
							&Spec.Certificate,
							format!(
								"{Field}: certificate `{Certificate_Value}` \
								 differs from manifest `{Recorded_Value}`"
							),
							Regen,
						));
					}
				}
			}
		}

		let Recorded_Inputs:BTreeMap<
			&str,
			&::Generator::Provenance::Model::Digest_Row::Struct,
		> = Entry
			.Inputs
			.iter()
			.map(|Each| (Each.Path.as_str(), Each))
			.collect();

		let Declared_Inputs:BTreeMap<&str, ()> = Spec
			.Inputs
			.iter()
			.map(|Each| (::Generator::Provenance::Digest::Clean(Each), ()))
			.collect();

		for Declared in &Spec.Inputs {
			let Path = ::Generator::Provenance::Digest::Clean(Declared);

			if !Recorded_Inputs.contains_key(Path) {
				Findings.push(Finding(
					&Spec.ID,
					Kind::ManifestInputMissing,
					Path,
					String::from("declared input has no recorded digest"),
					Regen,
				));

				continue;
			}

			let Some(Recorded) = Recorded_Inputs.get(Path) else {
				continue;
			};

			let Current = ::Generator::Provenance::Digest::Input_With(
				Root, Declared, Snapshot,
			);

			if Recorded.Kind == "Symbolic" || Current.Kind == "Symbolic" {
				if Recorded.Kind != Current.Kind {
					Findings.push(Finding(
						&Spec.ID,
						Kind::StaleInput,
						Path,
						format!(
							"input `{Path}`: recorded {} now {}",
							Recorded.Kind, Current.Kind
						),
						Regen,
					));
				}

				continue;
			}

			if Recorded.Kind != Current.Kind
				|| Recorded.SHA256 != Current.SHA256
			{
				Findings.push(Finding(
					&Spec.ID,
					match Current.Kind == "Missing" {
						true => Kind::MissingInput,

						false => Kind::StaleInput,
					},
					Path,
					format!(
						"input `{Path}`: recorded {} {} now {} {}",
						Recorded.Kind,
						Show(&Recorded.SHA256),
						Current.Kind,
						Show(&Current.SHA256)
					),
					Regen,
				));
			}
		}

		for Recorded in &Entry.Inputs {
			if !Declared_Inputs.contains_key(Recorded.Path.as_str()) {
				Findings.push(Finding(
					&Spec.ID,
					Kind::ManifestInputExtra,
					&Recorded.Path,
					String::from(
						"manifest records an input the ledger no longer \
						 declares",
					),
					Regen,
				));
			}
		}

		let Recorded_Outputs:BTreeMap<
			&str,
			&::Generator::Provenance::Model::Digest_Row::Struct,
		> = Entry
			.Outputs
			.iter()
			.map(|Each| (Each.Path.as_str(), Each))
			.collect();

		let Declared_Outputs:BTreeMap<&str, ()> =
			Spec.Outputs.iter().map(|Each| (Each.as_str(), ())).collect();

		for Path in &Spec.Outputs {
			if !Recorded_Outputs.contains_key(Path.as_str()) {
				// The provenance manifest is its own generator's output and
				// cannot record a digest of itself (see `Manifest::Build`);
				// accept the declared output without a recorded digest. Its
				// freshness is owned by the Derivation catalog check.
				if Spec.ID == ::Generator::Provenance::Contract::Domain_ID
					&& Path.as_str()
						== ::Generator::Provenance::Contract::Manifest_Relative
				{
					continue;
				}

				Findings.push(Finding(
					&Spec.ID,
					Kind::ManifestOutputMissing,
					Path,
					String::from("declared output has no recorded digest"),
					Regen,
				));

				continue;
			}

			let Some(Recorded) = Recorded_Outputs.get(Path.as_str()) else {
				continue;
			};

			if let Err(Why) =
				super::Header::Fn(Root, Path, &Spec.Producer, &Spec.Version)
			{
				Findings.push(Finding(
					&Spec.ID,
					Kind::HeaderMismatch,
					Path,
					Why,
					Regen,
				));
			}

			let Current = ::Generator::Provenance::Digest::Output_With(
				Root, Path, Snapshot,
			);

			if Recorded.Policy == "BuildOnly" && Current.Kind == "Missing" {
				continue;
			}

			if Current.Kind == "Missing" {
				Findings.push(Finding(
					&Spec.ID,
					Kind::MissingOutput,
					Path,
					format!(
						"output `{Path}` is missing (recorded {} {})",
						Recorded.Kind,
						Show(&Recorded.SHA256)
					),
					Regen,
				));

				continue;
			}

			if Recorded.Kind != Current.Kind
				|| Recorded.SHA256 != Current.SHA256
				|| Recorded.Policy != Current.Policy
			{
				Findings.push(Finding(
					&Spec.ID,
					Kind::DriftedOutput,
					Path,
					format!(
						"output `{Path}`: recorded {} {} now {} {}",
						Recorded.Kind,
						Show(&Recorded.SHA256),
						Current.Kind,
						Show(&Current.SHA256)
					),
					Regen,
				));
			}
		}

		for Recorded in &Entry.Outputs {
			if !Declared_Outputs.contains_key(Recorded.Path.as_str()) {
				Findings.push(Finding(
					&Spec.ID,
					Kind::ManifestOutputExtra,
					&Recorded.Path,
					String::from(
						"manifest records an output the ledger no longer \
						 declares",
					),
					Regen,
				));
			}
		}
	}

	Findings.sort_by(|A, B| {
		(&A.ID, &A.Kind, &A.Path).cmp(&(&B.ID, &B.Kind, &B.Path))
	});

	Findings.dedup();

	Ok(Findings)
}

/// Per-row artifact coverage over the generation ledger.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Coverage {
	/// Rows covered by a declared canonical certificate.
	pub Certificate:usize,

	/// Rows with outputs covered by a named gate/validator and no certificate.
	pub Gate:usize,

	/// Rows that emit no artifact (`DirectiveOnly`).
	pub Directive:usize,

	/// Rows with outputs and neither a certificate nor a gate.
	pub Uncovered:Vec<Finding>,
}

/// Classify every non-retired ledger row as certificate-covered, gate-covered,
/// directive-only or uncovered. Read-only.
///
/// # Errors
///
/// Returns a message when the generation ledger cannot be read.
pub fn Coverage(Root:&Path) -> Result<Coverage, String> {
	Coverage_From(Root, &crate::Registry::Ledger::Fn())
}

/// Classify every non-retired ledger row over an explicit ledger view.
pub fn Coverage_From(
	_Root:&Path,

	Ledger:&crate::Registry::Ledger::Struct,
) -> Result<Coverage, String> {
	let mut Report = Coverage::default();

	let Classify = |ID:&str,

	                Certificate:&str,

	                Certificate_Policy:&str,

	                Gate:&str,

	                Outputs:&[String],

	                Regen:&str,

	                Report:&mut Coverage| {
		let Regen = match Regen.is_empty() {
			true => ::Generator::Provenance::Contract::Regen_Command,

			false => Regen,
		};

		let Expected =
			::Generator::Provenance::Contract::Expected_Certificate_Policy(
				Outputs,
				Certificate,
				Gate,
			);

		if Outputs.is_empty() {
			if Certificate_Policy == "DirectiveOnly" {
				Report.Directive += 1;
			} else {
				Report.Uncovered.push(Finding(
					ID,
					Kind::InvalidPolicy,
					"",
					format!(
						"row emits no outputs but CertificatePolicy \
						 `{Certificate_Policy}` is not DirectiveOnly"
					),
					Regen,
				));
			}
		} else if Expected.is_empty() {
			Report.Uncovered.push(Finding(
				ID,
				Kind::MissingCoverage,
				"",
				String::from(
					"row emits outputs with neither a canonical certificate \
					 nor a named gate",
				),
				Regen,
			));
		} else if !::Generator::Provenance::Contract::Certificate_Policy_Allowed(
			Certificate_Policy,
		) || Certificate_Policy != Expected
		{
			Report.Uncovered.push(Finding(
				ID,
				Kind::InvalidPolicy,
				"",
				format!(
					"CertificatePolicy `{Certificate_Policy}` does not match \
					 the declared outputs, certificate and gate (expected \
					 `{Expected}`)"
				),
				Regen,
			));
		} else if Certificate_Policy == "Canonical" {
			Report.Certificate += 1;
		} else {
			Report.Gate += 1;
		}
	};

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		Classify(
			&Row.ID,
			&Row.Certificate,
			&Row.CertificatePolicy,
			&Row.Gate,
			&Row.Outputs,
			&Row.Regen,
			&mut Report,
		);
	}

	for Row in &Ledger.Artifacts {
		Classify(
			&Row.ID,
			&Row.Certificate,
			&Row.CertificatePolicy,
			&Row.Gate,
			&Row.Outputs,
			&Row.Regen,
			&mut Report,
		);
	}

	Report.Uncovered.sort_by(|A, B| {
		(&A.ID, &A.Kind, &A.Path).cmp(&(&B.ID, &B.Kind, &B.Path))
	});

	Report.Uncovered.dedup();

	Ok(Report)
}

/// Gate form: succeed when there are no findings, otherwise name the first
/// finding with its regeneration step and the total count.
pub fn Gate(Root:&Path) -> Result<(), String> {
	let Findings = Fn(Root)?;

	match Findings.first() {
		None => Ok(()),

		Some(First) => {
			Err(format!(
				"{} [{}] {}: {} (regen: {}); {} provenance finding(s) total",
				First.ID,
				First.Kind,
				First.Path,
				First.Detail,
				First.Regen,
				Findings.len()
			))
		},
	}
}
