//! # Ownership::Model: typed artifact ownership map rows
//!
//! ## Contract
//!
//! - `Producer`: one generator or derivation family from the generation ledger
//!   (`Owner`, crate, producer banner, source, inputs, outputs, certificate,
//!   gate, policy, regen).
//! - `Artifact`: one ownership row: path, kind, owner Element/crate, host
//!   Element, producer ID, declared consumers, checked-in/build-only/runtime
//!   redb storage, format, freshness/certificate and gate.
//! - `Finding`: one ownership gate failure with the artifact path, producer,
//!   consumer and detail.
//! - `Map`: the complete derived map (`Land.Ownership/1`) with producers,
//!   artifacts and findings.
//!
//! ## Limits
//!
//! - Plain data only; collection lives in `Collect`, checks in `Check` and
//!   rendering in `Render`.

/// One generator or derivation family from the generation ledger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Producer {
	/// Stable generator/derivation id.
	pub ID: String,

	/// `Generator` or `Artifact` (a declared derivation family).
	pub Kind: String,

	/// Owner Element/crate name from the ledger.
	pub Owner: String,

	/// Crate that owns the producer (`Library<Owner>`).
	pub Crate: String,

	/// Provenance producer banner name.
	pub Producer: String,

	/// Producer source relative to the Land root.
	pub Source: String,

	/// Generator version.
	pub Version: String,

	/// Output schema or certificate tag.
	pub Schema: String,

	/// Independent certificate path, or empty.
	pub Certificate: String,

	/// Gate or validator that owns semantic freshness.
	pub Gate: String,

	/// Exact regeneration command.
	pub Regen: String,

	/// Commit policy (`CheckedIn`, `BuildOnly`, `Mixed`, `DirectiveOnly`).
	pub Policy: String,

	/// Declared source-of-truth inputs.
	pub Inputs: Vec<String>,

	/// Declared generated outputs (files, directories or `path#Section`).
	pub Outputs: Vec<String>,
}

/// One artifact ownership row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {
	/// Artifact path relative to the Land root (or redb table key).
	pub Path: String,

	/// `File`, `Directory`, `Missing`, `BuildOutput`, `RuntimeStore` or
	/// `Unowned`.
	pub Kind: String,

	/// Owner Element/crate name of the producer, empty when unowned.
	pub Owner: String,

	/// Owning crate (`Library<Owner>`), empty when unowned.
	pub Crate: String,

	/// Element/crate that compiles or imports the artifact location.
	pub Host: String,

	/// Producer generator/derivation id, empty when unowned.
	pub Producer: String,

	/// Declared consumers: host Element, producer owner, and producer ids
	/// whose inputs name this artifact.
	pub Consumers: Vec<String>,

	/// `CheckedIn`, `BuildOnly` or `RuntimeRedb`.
	pub Storage: String,

	/// `TypedRust`, `TypedTypeScript`, `TOML`, `Binary`, `Proto`,
	/// `Markdown`, `CertificateJSON`, `JSONAllowed`, `LegacyJSON`,
	/// `InternalJSON`, `Directory` or `Other`.
	pub Format: String,

	/// Freshness record: `certificate:<path>`, `gate:<name>`, `redb`,
	/// `provenance-digest` or `none`.
	pub Freshness: String,

	/// Independent certificate path, or empty.
	pub Certificate: String,

	/// Gate or validator that owns semantic freshness.
	pub Gate: String,

	/// Whether a producer row declared this artifact.
	pub Declared: bool,

	/// Whether the artifact exists on disk (or in the redb store).
	pub Exists: bool,
}

/// One ownership gate finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
	/// Finding kind (`WriteOutsideOwnedPath`, `ArtifactWithoutProducer`,
	/// `ConsumerReadUndeclared`, `InternalJSONArtifact`, `MissingArtifact`).
	pub Kind: String,

	/// Artifact or referenced generated path.
	pub Path: String,

	/// Producer id involved, when known.
	pub Producer: String,

	/// Consumer Element/crate involved, when known.
	pub Consumer: String,

	/// Exact detail (source location, missing regeneration or migration).
	pub Detail: String,
}

/// The complete typed ownership map (`Land.Ownership/1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Map {
	/// Map schema tag.
	pub Schema: String,

	/// Producer that wrote this map.
	pub Generator: String,

	/// Producer rows sorted by id.
	pub Producers: Vec<Producer>,

	/// Artifact rows sorted by path.
	pub Artifacts: Vec<Artifact>,

	/// Gate findings sorted by kind, path, consumer, producer and detail.
	pub Findings: Vec<Finding>,
}

impl Map {
	/// Number of artifact rows with the given format.
	pub fn Format_Count(&self, Format: &str) -> usize {
		self.Artifacts.iter().filter(|Each| Each.Format == Format).count()
	}

	/// Number of artifact rows with the given storage.
	pub fn Storage_Count(&self, Storage: &str) -> usize {
		self.Artifacts.iter().filter(|Each| Each.Storage == Storage).count()
	}

	/// Number of findings with the given kind.
	pub fn Finding_Count(&self, Kind: &str) -> usize {
		self.Findings.iter().filter(|Each| Each.Kind == Kind).count()
	}
}
