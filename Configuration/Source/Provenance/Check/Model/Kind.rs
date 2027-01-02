//! # Provenance::Check::Model::Kind: typed classification of one provenance finding
//!
//! ## Contract
//!
//! - `Kind`: the closed typed classification of every provenance finding
//!   (stale, drifted, missing, extra, unknown, invalid, metadata, header,
//!   certificate and coverage). `As_Str` is the stable wire spelling,
//!   `From_Problem_Code` maps `Hosted::Certificate::Problem.Code` values (an
//!   unlisted domain finding code stays `Kind::DomainFinding` and keeps its
//!   original code in `Detail`), and `Display` renders `As_Str`.
//!
//! ## Limits
//!
//! - Classification only; the checking and coverage leaves build and compare
//!   findings.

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

pub mod As_Str;

pub mod From_Problem_Code;

pub mod ImplDisplay;
