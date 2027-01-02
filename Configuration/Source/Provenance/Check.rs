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
//!   checks over an explicit typed ledger view
//!   (`Registry::Ledger::RegistryLedgerRow`).
//! - `Fn_With(Root, Snapshot)` and `Fn_From_With(Root, &Ledger, Snapshot)`
//!   accept one caller-owned `Store::Derived::Read::Snapshot` so a caller that
//!   also reads the stored manifest shares one verified read transaction; `Fn`
//!   and `Fn_From` open one snapshot per call.
//! - Declared inputs are compared through `Digest::Clean`, the same
//!   canonicalizer `Digest::Input` uses when recording manifest paths, so a
//!   parenthetical ledger annotation such as `Target/Knowledge.redb (Editor
//!   plan)` stays metadata and matches the recorded `Target/Knowledge.redb` row
//!   instead of producing a missing/extra pair.
//! - Merkle/digest-tree verification: one `Digest::Session::Struct` memoizes every
//!   declared input/output/section/file/directory/glob digest across the
//!   parallel metadata pass and the recorded-manifest comparison; each
//!   certificate input/output section is folded through `Merkle::Root` and a
//!   passing certificate check is recorded through `Validate::Incremental`
//!   keyed by certificate content, current section roots and ledger authority,
//!   so an unchanged certificate reuses its verified pass and only a changed
//!   certificate, section or authority re-runs `Certificate::{Verify,Fresh}`;
//!   inside a full/release bypass scope the probe misses and no outcome is
//!   recorded. The recorded-vs-current input section is compared by its Merkle
//!   root (equal roots prove every row equal) and only a changed section runs
//!   the per-row stale/missing/extra comparison.
//! - Shard-aware verification: `Fn_From_With_Shards` runs
//!   `Provenance::Shard::Verify` once through the shared
//!   `Validate::Incremental` outcome ledger, reports each `Store::Shard`
//!   manifest/digest/partition problem as a `ShardMismatch` finding, and passes
//!   the per-shard Merkle roots into `Certificate_Check_Identity` and
//!   `Context_Digest_With`; a certificate touching an unchanged shard reuses
//!   its verified pass and only certificates touching a changed shard
//!   recompute.
//! - Full/Release bypass: `Fn_From_With_Shards` captures `Bypass_Active()`
//!   before each parallel dispatch and calls `Bypass_Scope::Inherit` on every
//!   worker so `Validate_Metadata` certificate `Probe`/`Record` stay no-ops
//!   under a full/release bypass scope (rayon workers do not inherit
//!   thread-local scopes).
//! - `MUST` report every finding in deterministic `(ID, Kind, Path)` order and
//!   never stop at the first one.
//! - `MUST NOT` write repository artifacts; a missing manifest is the finding
//!   `MissingManifest`, not an error. Passing certificate outcomes are recorded
//!   only in the shared `Hosted::Stage::Cache` verification ledger through
//!   `Validate::Incremental`; failed outcomes are never recorded.
//!
//! ## Limits
//!
//! - Digest comparison proves drift since the manifest was written, not that a
//!   generator's semantic invariants hold; those stay with its own check.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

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

	/// A Store::Shard manifest, digest, partition or per-shard verification
	/// problem reported by `Provenance::Shard::Verify`.
	ShardMismatch,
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
			Kind::ShardMismatch => "ShardMismatch",
		}
	}

	/// Classify one `Hosted::Certificate::Problem.Code`. A code outside the
	/// canonical certificate vocabulary is a `DomainFinding`.
	pub fn From_Problem_Code(Code: &str) -> Self {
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
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(self.As_Str())
	}
}

/// One provenance finding with its exact regeneration step.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Finding {
	/// Owning ledger row id, or `Manifest` for a manifest-level finding.
	pub ID: String,

	/// Typed finding classification.
	pub Kind: Kind,

	/// Repository-relative path the finding names, or empty.
	pub Path: String,

	/// Human-readable detail with recorded and current values.
	pub Detail: String,

	/// Exact regeneration command for the owning row.
	pub Regen: String,
}

fn Finding(
	ID: &str,

	Kind: Kind,

	Path: &str,

	Detail: String,

	Regen: &str,
) -> Finding {
	Finding {
		ID: ID.to_string(),

		Kind,

		Path: Path.to_string(),

		Detail,

		Regen: Regen.to_string(),
	}
}

struct Spec {
	ID: String,

	Producer: String,

	Version: String,

	Schema: String,

	Certificate: String,

	Regen: String,

	Policy: String,

	Certificate_Policy: String,

	Gate: String,

	Inputs: Vec<String>,

	Outputs: Vec<String>,
}

/// Minimal typed header read when a declared certificate is not a canonical
/// `Land.Certificate/1` document: a legacy domain certificate still declares
/// its own schema or version, and a mismatch against the ledger row schema is
/// reported as `CertificateSchema` instead of a generic parse error.
#[derive(serde::Deserialize)]
struct Schema_Probe {
	#[serde(default)]
	Schema: String,

	#[serde(default)]
	Version: String,
}

fn Show(SHA: &str) -> &str {
	match SHA.is_empty() {
		true => "-",

		false => SHA,
	}
}

fn Validate_Metadata(
	Root: &Path,

	Row: &Spec,

	Source: &str,

	Findings: &mut Vec<Finding>,

	Session: &::Generator::Provenance::Digest::Session::Struct<'_>,

	Shard_Roots: &[(String, String)],
) -> Option<Hosted::Derivation::Certificate> {
	Hosted::Scan::Cache::Bind(Root);

	let mut Parsed_Certificate: Option<Hosted::Derivation::Certificate> = None;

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

		let Scanned = Hosted::Scan::File::Parsed::<(
			String,
			Result<Hosted::Derivation::Certificate, String>,
		)>("provenance-certificate", &At, |Text| {
			(Text.to_string(), Hosted::Certificate::Parse(Text))
		});

		match Scanned {
			Err(Why) => {
				Findings.push(Finding(
					&Row.ID,
					Kind::CertificateMissing,
					&Row.Certificate,
					format!("certificate `{}`: {Why}", Row.Certificate),
					Regen,
				));
			},

			Ok(Scanned) => {
				let (Text, Certificate) = Scanned.as_ref();

				match Certificate {
					Ok(Cert) => {
						if Cert.Schema == Hosted::Certificate::Schema {
							let Stage = "Maintain.Provenance.Certificate";

							let Name = Row.ID.as_str();

							let Identity = Certificate_Check_Identity(
								Row,
								Cert,
								Text.as_str(),
								Session,
								Shard_Roots,
							);

							let Cached = match &Identity {
								Ok(Identity) => {
									crate::Validate::Incremental::Probe(
										Root, Identity, Stage, Name,
									)
									.Is_Hit()
								},

								Err(_) => false,
							};

							if !Cached {
								let Before = Findings.len();

								if !Cert.Generator.is_empty() {
									if let Some(Problem) =
										Hosted::Certificate::Check_Generator(
											Cert,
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

								for Problem in Hosted::Certificate::Verify(Cert)
									.into_iter()
									.chain(
										::Generator::Provenance::Digest::Certificate::Fresh_Certificate_Session::Fn(
											Cert, Root, Session,
										),
									)

								{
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

								if Findings.len() == Before {
									if let Ok(Identity) = &Identity {
										let _ = crate::Validate::Incremental::Record(
											Root, Identity, Stage, Name,
										);
									}
								}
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

						Parsed_Certificate = Some(Cert.clone());
					},

					Err(Why) => {
						match serde_json::from_str::<Schema_Probe>(
							Text.as_str(),
						) {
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

	Parsed_Certificate
}

/// Semantic cache identity of one canonical certificate check: the exact
/// certificate content digest, the Merkle roots of its current input and
/// output sections, the ledger row's producer/version/schema/certificate
/// authority and the checker's closed vocabulary. A changed certificate byte,
/// section row, authority field or checker version produces a different
/// identity, so only an unchanged passing outcome is reused.
fn Certificate_Check_Identity(
	Row: &Spec,

	Cert: &Hosted::Derivation::Certificate,

	Text: &str,

	Session: &::Generator::Provenance::Digest::Session::Struct<'_>,

	Shard_Roots: &[(String, String)],
) -> Result<Hosted::Stage::Cache::Identity, String> {
	let Stage = "Maintain.Provenance.Certificate";

	let Name = Row.ID.as_str();

	let Content = Hosted::Digest::Bytes::Fn(Text.as_bytes());

	let Inputs = Session.Certificate_Section_Root(Cert, &Cert.Inputs);

	let Outputs = Session.Certificate_Section_Root(Cert, &Cert.Outputs);

	let Shards = super::Shard::Certificate_Shard_Digest(Shard_Roots, Cert);

	let Input = Hosted::Stage::Digest_Parts(&[
		"land.provenance-certificate-input/1",
		Content.as_str(),
		Inputs.as_str(),
		Outputs.as_str(),
		Shards.as_str(),
	]);

	let Owner = Hosted::Stage::Digest_Parts(&[
		"land.provenance-certificate-owner/1",
		Row.Producer.as_str(),
		Row.Version.as_str(),
		Row.Schema.as_str(),
		Row.Certificate.as_str(),
	]);

	let Generator = Hosted::Stage::Digest_Parts(&[
		"land.provenance-certificate-generator/1",
		Hosted::Certificate::Schema,
		Hosted::Derivation::MachineVersion,
		::Generator::Provenance::Contract::Domain_Version,
	]);

	let Configuration = crate::Validate::Incremental::Configuration_Digest(
		Stage,
		Name,
		&[
			("policy", Row.Policy.as_str()),
			("certificate_policy", Row.Certificate_Policy.as_str()),
		],
	);

	crate::Validate::Incremental::Identity_From_Digests(
		&crate::Validate::Incremental::Namespace_Of(Stage),
		Stage,
		Name,
		&Input,
		&Owner,
		&Generator,
		&Configuration,
	)
}

/// Semantic context digest of the ledger and certificate state one provenance
/// check verifies: every non-retired generator row and artifact row field,
/// each generator source's existence, and every declared certificate's content
/// digest plus current input/output Merkle section roots. Combined with the
/// fresh manifest base key and the stored manifest digest it proves the check
/// findings are unchanged, so the shared `Validate::Incremental` pass outcome
/// can be reused.
pub fn Context_Digest(
	Root: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> String {
	let Shard_Roots = super::Shard::Roots(Root).unwrap_or_default();

	Context_Digest_With(Root, Ledger, Snapshot, &Shard_Roots)
}

/// `Context_Digest` over caller-supplied per-shard Merkle roots, so a caller
/// that already verified the shards does not read the store member tables a
/// second time.
pub fn Context_Digest_With(
	Root: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,

	Shard_Roots: &[(String, String)],
) -> String {
	let Session = ::Generator::Provenance::Digest::Session::Struct::New(Root, Snapshot);

	let mut Parts: Vec<String> = Vec::new();

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		Parts.push(
			[
				String::from("generator"),
				Row.ID.clone(),
				Row.Owner.clone(),
				Row.Producer.clone(),
				Row.Version.clone(),
				Row.Schema.clone(),
				Row.Certificate.clone(),
				Row.Regen.clone(),
				Row.Policy.clone(),
				Row.CertificatePolicy.clone(),
				Row.Gate.clone(),
				Row.Source.clone(),
				String::from(Source_Exists(Root, &Row.Source)),
				Row.Model.clone(),
				Row.Renderer.clone(),
				Row.Effect.clone(),
				Row.Inputs.join("\u{1e}"),
				Row.Outputs.join("\u{1e}"),
				Certificate_Context(
					Root,
					&Session,
					&Row.Certificate,
					Shard_Roots,
				),
			]
			.join("\u{1f}"),
		);
	}

	for Row in &Ledger.Artifacts {
		Parts.push(
			[
				String::from("artifact"),
				Row.ID.clone(),
				Row.Domain.clone(),
				Row.Producer.clone(),
				Row.Version.clone(),
				Row.Schema.clone(),
				Row.Certificate.clone(),
				Row.Regen.clone(),
				Row.Policy.clone(),
				Row.CertificatePolicy.clone(),
				Row.Gate.clone(),
				Row.Source.clone(),
				String::from(Source_Exists(Root, &Row.Source)),
				Row.Inputs.join("\u{1e}"),
				Row.Outputs.join("\u{1e}"),
				Certificate_Context(
					Root,
					&Session,
					&Row.Certificate,
					Shard_Roots,
				),
			]
			.join("\u{1f}"),
		);
	}

	Parts.push(format!(
		"shards\u{1f}{}",
		Store::Shard::Merkle::Root_All_From_Roots(Shard_Roots)
	));

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

fn Source_Exists(Root: &Path, Source: &str) -> &'static str {
	match Source.is_empty() || Root.join(Source).is_file() {
		true => "1",

		false => "0",
	}
}

fn Certificate_Context(
	Root: &Path,

	Session: &::Generator::Provenance::Digest::Session::Struct<'_>,

	Relative: &str,

	Shard_Roots: &[(String, String)],
) -> String {
	if Relative.is_empty() {
		return String::from("-");
	}

	let Scanned =
		Hosted::Scan::File::Parsed::<(
			String,
			Result<Hosted::Derivation::Certificate, String>,
		)>("provenance-certificate", &Root.join(Relative), |Text| {
			(Text.to_string(), Hosted::Certificate::Parse(Text))
		});

	let Ok(Scanned) = Scanned else {
		return String::from("missing");
	};

	let (Text, Certificate) = Scanned.as_ref();

	let Content = Hosted::Digest::Bytes::Fn(Text.as_bytes());

	match Certificate {
		Ok(Cert) => {
			let Inputs = Session.Certificate_Section_Root(Cert, &Cert.Inputs);

			let Outputs = Session.Certificate_Section_Root(Cert, &Cert.Outputs);

			let Shards =
				super::Shard::Certificate_Shard_Digest(Shard_Roots, Cert);

			format!("{Content}\u{1f}{Inputs}\u{1f}{Outputs}\u{1f}{Shards}")
		},

		Err(_) => format!("{Content}\u{1f}invalid"),
	}
}

/// Verify every provenance row and digest; return all findings.
pub fn Fn(Root: &Path) -> Result<Vec<Finding>, String> {
	Fn_From(Root, &crate::Registry::Ledger::Fn())
}

/// Verify every provenance row and digest over an explicit ledger view.
pub fn Fn_From(
	Root: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,
) -> Result<Vec<Finding>, String> {
	let Snapshot = ::Generator::Provenance::Digest::Section::Open_Derived_Snapshot::Fn(Root);

	Fn_From_With(Root, Ledger, Snapshot.as_ref())
}

/// Verify every provenance row and digest through one caller-owned derived
/// read snapshot.
pub fn Fn_With(
	Root: &Path,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> Result<Vec<Finding>, String> {
	Fn_From_With(Root, &crate::Registry::Ledger::Fn(), Snapshot)
}

/// Verify every provenance row and digest over an explicit ledger view and
/// one caller-owned derived read snapshot.
pub fn Fn_From_With(
	Root: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> Result<Vec<Finding>, String> {
	Ok(Fn_From_With_Shards(Root, Ledger, Snapshot, None)?.0)
}

/// `Fn_From_With` returning the per-shard verification results beside the
/// findings; `Shards` lets a caller that already ran
/// `Provenance::Shard::Verify` reuse the same results without reading the
/// store member tables twice.
pub fn Fn_From_With_Shards(
	Root: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,

	Shards: Option<Vec<super::Shard::Shard_Result>>,
) -> Result<(Vec<Finding>, Vec<super::Shard::Shard_Result>), String> {
	Hosted::Scan::Cache::Bind(Root);

	let mut Findings: Vec<Finding> = Vec::new();

	let Shards = match Shards {
		Some(Shards) => Shards,

		None => {
			match super::Shard::Verify(Root, true) {
				Ok(Shards) => Shards,

				Err(Why) => {
					Findings.push(Finding(
						"Shard",
						Kind::ShardMismatch,
						Common::Profile::Layout::Build::StoreFile::Const,
						format!("per-shard verification: {Why}"),
						::Generator::Provenance::Contract::Regen_Command,
					));

					Vec::new()
				},
			}
		},
	};

	let Shard_Roots: Vec<(String, String)> = Shards
		.iter()
		.map(|Each| (Each.Shard.clone(), Each.Root.clone()))
		.collect();

	for Problem in super::Shard::Problems(&Shards) {
		let ID = match Problem.Shard.is_empty() {
			true => String::from("Shard/Partition"),

			false => format!("Shard/{}", Problem.Shard),
		};

		let Path = match Problem.Family.is_empty() {
			true => {
				String::from(Common::Profile::Layout::Build::StoreFile::Const)
			},

			false => {
				format!(
					"{}#{}",
					Common::Profile::Layout::Build::StoreFile::Const,
					Problem.Family
				)
			},
		};

		Findings.push(Finding(
			&ID,
			Kind::ShardMismatch,
			&Path,
			Problem.Reason,
			::Generator::Provenance::Contract::Regen_Command,
		));
	}

	let mut Rows: Vec<(Spec, String)> = Vec::new();

	let mut Seen_IDs: BBTreeMap<String, ()> = BBTreeMap::new();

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

		Rows.push((
			Spec {
				ID: Row.ID.clone(),

				Producer: Row.Producer.clone(),

				Version: Row.Version.clone(),

				Schema: Row.Schema.clone(),

				Certificate: Row.Certificate.clone(),

				Regen: Row.Regen.clone(),

				Policy: Row.Policy.clone(),

				Certificate_Policy: Row.CertificatePolicy.clone(),

				Gate: Row.Gate.clone(),

				Inputs: Row.Inputs.clone(),

				Outputs: Row.Outputs.clone(),
			},
			Row.Source.clone(),
		));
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

		Rows.push((
			Spec {
				ID: Row.ID.clone(),

				Producer: Row.Producer.clone(),

				Version: Row.Version.clone(),

				Schema: Row.Schema.clone(),

				Certificate: Row.Certificate.clone(),

				Regen: Row.Regen.clone(),

				Policy: Row.Policy.clone(),

				Certificate_Policy: Row.CertificatePolicy.clone(),

				Gate: Row.Gate.clone(),

				Inputs: Row.Inputs.clone(),

				Outputs: Row.Outputs.clone(),
			},
			Row.Source.clone(),
		));
	}

	// One digest session is shared by the metadata/certificate pass and the
	// recorded-manifest comparison pass below: each declared input, output,
	// section, file, directory and glob is hashed once for the whole check.
	let Session = ::Generator::Provenance::Digest::Session::Struct::New(Root, Snapshot);

	// The full/release bypass scope is thread-local and rayon workers do not
	// inherit it; capture it before dispatch and re-enter on each worker so
	// certificate probe/record stay no-ops during full runs.
	let Bypass = crate::Validate::Incremental::Bypass_Active();

	// Each row's metadata and certificate freshness check reads only its own
	// certificate and declared inputs/outputs, so the rows run concurrently on
	// the shared Maintain rayon pool; the findings are folded in ledger order
	// before the final deterministic (ID, Kind, Path) sort and dedup. The
	// parsed certificate is returned so the comparison pass never re-reads it.
	let Validated: Vec<(
		Vec<Finding>,
		Option<Hosted::Derivation::Certificate>,
	)> = ::Runtime::Pool::Ordered::Fn::Fn(&Rows, |(Spec, Source)| {
		let _Bypass =
			crate::Validate::Incremental::Bypass_Scope::Inherit(Bypass);

		let mut Local: Vec<Finding> = Vec::new();

		let Parsed = Validate_Metadata(
			Root,
			Spec,
			Source,
			&mut Local,
			&Session,
			&Shard_Roots,
		);

		Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>((Local, Parsed))
	})
	.unwrap_or_else(|_| {
		Rows.iter()
			.map(|(Spec, Source)| {
				let mut Local: Vec<Finding> = Vec::new();

				let Parsed = Validate_Metadata(
					Root,
					Spec,
					Source,
					&mut Local,
					&Session,
					&Shard_Roots,
				);

				(Local, Parsed)
			})
			.collect()
	});

	let mut Specs: Vec<Spec> = Vec::with_capacity(Rows.len());

	let mut Certificates: BBTreeMap<String, Hosted::Derivation::Certificate> =
		BBTreeMap::new();

	for ((Spec, _), (Local, Parsed)) in Rows.into_iter().zip(Validated) {
		Findings.extend(Local);

		if let Some(Cert) = Parsed {
			Certificates.insert(Spec.ID.clone(), Cert);
		}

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

			return Ok((Findings, Shards));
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

	let mut Recorded: BBTreeMap<
		String,
		&::Generator::Provenance::Model::Entry::ModelEntryRow,
	> = BBTreeMap::new();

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

	let Declared_IDs: BBTreeMap<String, ()> =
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

	// Each row's recorded manifest fields, certificate identity and current
	// input/output digests are independent reads; the rows run concurrently on
	// the shared Maintain rayon pool and the findings are folded in ledger
	// order before the final deterministic sort and dedup.
	let Checked: Vec<Vec<Finding>> =
		::Runtime::Pool::Ordered::Fn::Fn(&Specs, |Spec| {
			let _Bypass =
				crate::Validate::Incremental::Bypass_Scope::Inherit(Bypass);

			let mut Local: Vec<Finding> = Vec::new();

			Check_Recorded(
				Root,
				Spec,
				&Recorded,
				&Certificates,
				&Session,
				&mut Local,
			);

			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Local)
		})
		.unwrap_or_else(|_| {
			Specs
				.iter()
				.map(|Spec| {
					let mut Local: Vec<Finding> = Vec::new();

					Check_Recorded(
						Root,
						Spec,
						&Recorded,
						&Certificates,
						&Session,
						&mut Local,
					);

					Local
				})
				.collect()
		});

	for Local in Checked {
		Findings.extend(Local);
	}

	Findings.sort_by(|A, B| {
		(&A.ID, &A.Kind, &A.Path).cmp(&(&B.ID, &B.Kind, &B.Path))
	});

	Findings.dedup();

	Ok((Findings, Shards))
}

/// Verify one ledger row's recorded manifest fields, certificate identity and
/// current input/output digests into `Findings`.
fn Check_Recorded(
	Root: &Path,

	Spec: &Spec,

	Recorded: &BBTreeMap<
		String,
		&::Generator::Provenance::Model::Entry::ModelEntryRow,
	>,

	Certificates: &BBTreeMap<String, Hosted::Derivation::Certificate>,

	Session: &::Generator::Provenance::Digest::Session::Struct<'_>,

	Findings: &mut Vec<Finding>,
) {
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

		return;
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
	// it must still equal the certificate parsed for this row in the metadata
	// pass (one read per row, never a second read here).
	if !Spec.Certificate.is_empty() {
		if let Some(Cert) = Certificates.get(&Spec.ID) {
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

	let Recorded_Inputs: BBTreeMap<
		&str,
		&::Generator::Provenance::Model::Digest_Row::ModelDigest_RowRow,
	> = Entry.Inputs.iter().map(|Each| (Each.Path.as_str(), Each)).collect();

	let Declared_Inputs: BBTreeMap<&str, ()> = Spec
		.Inputs
		.iter()
		.map(|Each| (::Generator::Provenance::Digest::Declared::Clean::Fn(Each), ()))
		.collect();

	// Merkle section verification: the recorded input section and the current
	// input section are folded into per-subtree roots. No changed subtree and
	// the same declared/recorded path set prove every leaf (path, kind, digest,
	// bytes, policy) equal, so only a changed section runs the per-row
	// stale/missing/extra comparison.
	let Current_Input_Rows: Vec<
		::Generator::Provenance::Model::Digest_Row::ModelDigest_RowRow,
	> = Declared_Inputs.keys().map(|Path| Session.Input(*Path)).collect();

	let Unchanged_Inputs = Declared_Inputs.len() == Recorded_Inputs.len()
		&& Declared_Inputs
			.keys()
			.all(|Path| Recorded_Inputs.contains_key(Path))
		&& ::Generator::Provenance::Merkle::Changed_Subtrees(
			&Entry.Inputs,
			&Current_Input_Rows,
		)
		.is_empty();

	if !Unchanged_Inputs {
		for Declared in &Spec.Inputs {
			let Path = ::Generator::Provenance::Digest::Declared::Clean::Fn(Declared);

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

			let Current = Session.Input(Declared);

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
	}

	let Recorded_Outputs: BBTreeMap<
		&str,
		&::Generator::Provenance::Model::Digest_Row::ModelDigest_RowRow,
	> = Entry.Outputs.iter().map(|Each| (Each.Path.as_str(), Each)).collect();

	let Declared_Outputs: BBTreeMap<&str, ()> =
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

		let Current = Session.Output(Path);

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

/// Per-row artifact coverage over the generation ledger.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Coverage {
	/// Rows covered by a declared canonical certificate.
	pub Certificate: ContainerCount,

	/// Rows with outputs covered by a named gate/validator and no certificate.
	pub Gate: ContainerCount,

	/// Rows that emit no artifact (`DirectiveOnly`).
	pub Directive: ContainerCount,

	/// Rows with outputs and neither a certificate nor a gate.
	pub Uncovered: Vec<Finding>,
}

impl Coverage {
	/// Container single-unit measurement of ledger coverage: covered rows over
	/// all classified rows.
	pub fn Measure(&self) -> ContainerMeasure {
		let Covered = self.Certificate + self.Gate + self.Directive;

		let Total = Covered + ContainerCount::New(self.Uncovered.len() as u64);

		ContainerMeasure {
			Count: Total,

			Coverage: ContainerRatio::Coverage(Covered, Total),

			Fulfillment: ContainerRatio::Fulfillment(Covered, Total),
			..ContainerMeasure::default()
		}
	}
}

/// Classify every non-retired ledger row as certificate-covered, gate-covered,
/// directive-only or uncovered. Read-only.
///
/// # Errors
///
/// Returns a message when the generation ledger cannot be read.
pub fn Coverage(Root: &Path) -> Result<Coverage, String> {
	Coverage_From(Root, &crate::Registry::Ledger::Fn())
}

/// Classify every non-retired ledger row over an explicit ledger view.
pub fn Coverage_From(
	_Root: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,
) -> Result<Coverage, String> {
	let mut Report = Coverage::default();

	let Classify = |ID: &str,

	                Certificate: &str,

	                Certificate_Policy: &str,

	                Gate: &str,

	                Outputs: &[String],

	                Regen: &str,

	                Report: &mut Coverage| {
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
				Report.Directive += ContainerCount::One();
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
			Report.Certificate += ContainerCount::One();
		} else {
			Report.Gate += ContainerCount::One();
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
pub fn Gate(Root: &Path) -> Result<(), String> {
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

#[cfg(test)]
mod Test {
	use super::*;

	struct Temp {
		Root: std::path::PathBuf,
	}

	impl Temp {
		fn Create(Label: &str) -> Self {
			static NEXT: std::sync::atomic::AtomicUsize =
				std::sync::atomic::AtomicUsize::new(0);

			let Root = std::env::temp_dir().join(format!(
				"land-provenance-context-{Label}-{}-{}",
				std::process::id(),
				NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
			));

			let _ = std::fs::remove_dir_all(&Root);

			std::fs::create_dir_all(&Root).expect("create temporary root");

			Temp { Root }
		}
	}

	impl Drop for Temp {
		fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
	}

	fn Certificate(
		Root: &Path,

		Version: &str,
	) -> Hosted::Derivation::Certificate {
		Hosted::Derivation::Certificate {
			Schema: Hosted::Certificate::Schema.to_string(),

			Machine: Hosted::Derivation::MachineVersion.to_string(),

			Domain: String::from("Maintain.Test"),

			Generator: String::from("Maintain Test"),

			Version: Version.to_string(),

			Input: Hosted::Derivation::Key(String::new()),

			Key: Hosted::Derivation::Key(String::new()),

			Dependencies: Vec::new(),

			Stages: Vec::new(),

			Inputs: vec![
				Hosted::Certificate::DigestRow::From_File(Root, "Input.txt")
					.expect("input row"),
			],

			Outputs: Vec::new(),

			Findings: Vec::new(),

			Invariants: Vec::new(),

			Regen: String::from("Maintain Test"),

			Policy: String::from("CheckedIn"),

			Metadata: Default::default(),
		}
	}

	fn Ledger() -> crate::Registry::Ledger::RegistryLedgerRow {
		crate::Registry::Ledger::RegistryLedgerRow {
			Schema: String::from("Land.Generation/1"),

			Owners: Vec::new(),

			Generators: vec![crate::Registry::Ledger::Row::LedgerRowRow {
				ID: String::from("Maintain.Test"),

				Owner: String::from("Maintain"),

				Producer: String::from("Maintain Test"),

				Source: String::from("Source.rs"),

				Version: String::from("test/1"),

				Schema: String::from("Test/1"),

				Certificate: String::from("Cert.json"),

				Regen: String::from("Maintain Test"),

				Policy: String::from("CheckedIn"),

				CertificatePolicy: String::from("Canonical"),

				Status: String::from("Registered"),

				Model: String::from("Model"),

				Inputs: vec![String::from("Input.txt")],

				Outputs: vec![String::from("Output.txt")],

				Renderer: String::from("Raw"),

				Effect: String::from("Write"),

				Gate: String::from("TestGate"),

				..Default::default()
			}],

			Artifacts: Vec::new(),

			Findings: Vec::new(),

			Overlaps: Vec::new(),

			EmissionExemptions: Vec::new(),

			EmissionBaseline: Vec::new(),
		}
	}

	#[test]
	fn ContextDigestTracksLedgerCertificateAndSourceState() {
		let Temp = Temp::Create("context");

		let Root = &Temp.Root;

		std::fs::write(Root.join("Source.rs"), "// source\n")
			.expect("write source");

		std::fs::write(Root.join("Input.txt"), "input\n").expect("write input");

		std::fs::write(Root.join("Output.txt"), "output\n")
			.expect("write output");

		let Cert = Certificate(Root, "test/1");

		let Text =
			Hosted::Certificate::JSON(&Cert).expect("render certificate");

		std::fs::write(Root.join("Cert.json"), &Text)
			.expect("write certificate");

		let View = Ledger();

		let First = Context_Digest(Root, &View, None);

		assert_eq!(First, Context_Digest(Root, &View, None));

		// A changed certificate input row changes the certificate section root.
		std::fs::write(Root.join("Input.txt"), "changed\n")
			.expect("change input");

		assert_ne!(First, Context_Digest(Root, &View, None));

		std::fs::write(Root.join("Input.txt"), "input\n")
			.expect("restore input");

		assert_eq!(First, Context_Digest(Root, &View, None));

		// Certificate content changes the identity.
		let Other = Certificate(Root, "test/2");

		let Other_Text =
			Hosted::Certificate::JSON(&Other).expect("render other");

		std::fs::write(Root.join("Cert.json"), &Other_Text)
			.expect("write other");

		assert_ne!(First, Context_Digest(Root, &View, None));

		std::fs::write(Root.join("Cert.json"), &Text)
			.expect("restore certificate");

		assert_eq!(First, Context_Digest(Root, &View, None));

		// Source presence changes the identity.
		std::fs::remove_file(Root.join("Source.rs")).expect("remove source");

		assert_ne!(First, Context_Digest(Root, &View, None));

		std::fs::write(Root.join("Source.rs"), "// source\n")
			.expect("restore source");

		// Ledger metadata changes the identity.
		let mut Changed = Ledger();

		Changed.Generators[0].Gate = String::from("OtherGate");

		assert_ne!(First, Context_Digest(Root, &Changed, None));

		// Ledger declaration changes the identity.
		let mut Declared = Ledger();

		Declared.Generators[0].Inputs.push(String::from("Extra.txt"));

		assert_ne!(First, Context_Digest(Root, &Declared, None));
	}
}

use Common::Notice::{ContainerCount, ContainerMeasure, ContainerRatio};
