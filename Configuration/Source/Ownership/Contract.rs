//! # Ownership::Contract: schema tags, projection path and ownership vocabulary
//!
//! ## Contract
//!
//! - Holds the ownership map schema, derivation identity, projection path,
//!   owner/crate spelling and the closed format/storage/finding vocabulary
//!   shared by the collector, renderer, emitter and gate.
//! - `Host`: the Element/crate whose tree or runtime compiles the artifact.
//!
//! ## Limits
//!
//! - Constants and pure projections only; no file reads or writes.

/// Ownership map schema tag.
pub const Schema: &str = "Land.Ownership/1";

/// Shared derivation domain id.
pub const Domain_ID: &str = "Maintain.Ownership";

/// Shared derivation domain version.
pub const Domain_Version: &str = "ownership/1";

/// Producer named in banners, certificates and the map header.
pub const Generator: &str = "Maintain Ownership";

/// Exact command that regenerates the map artifact.
pub const Regen_Command: &str = "cargo run -q -p Maintain -- Ownership";

/// Canonical TOML ownership map artifact; never parsed for build decisions.
pub const Map_Artifact_Relative: &str =
	Common::Profile::Layout::Build::GeneratedOwnershipFile::Const;

/// Storage: checked-in artifact.
pub const Storage_CheckedIn: &str = "CheckedIn";

/// Storage: per-build artifact under `Target` or a build-only generated root.
pub const Storage_BuildOnly: &str = "BuildOnly";

/// Storage: runtime rows in `Target/Knowledge.redb`.
pub const Storage_RuntimeRedb: &str = "RuntimeRedb";

/// Finding: a producer source references a generated path outside its declared
/// outputs and inputs.
pub const Finding_Write_Outside_Owned_Path: &str = "WriteOutsideOwnedPath";

/// Finding: an artifact on disk or in the ledger has no owner/producer.
pub const Finding_Artifact_Without_Producer: &str = "ArtifactWithoutProducer";

/// Finding: a consumer reads an artifact not declared for it.
pub const Finding_Consumer_Read_Undeclared: &str = "ConsumerReadUndeclared";

/// Finding: an internal JSON artifact is present.
pub const Finding_Internal_JSON: &str = "InternalJSONArtifact";

/// Finding: a declared checked-in output is missing on disk.
pub const Finding_Missing_Artifact: &str = "MissingArtifact";

/// Finding: two checked-in generated artifacts hold byte-identical content.
pub const Finding_Duplicate_Content: &str = "DuplicateArtifactContent";

/// Schema tag of the content-addressed artifact manifest.
pub const Manifest_Schema: &str = "Land.ArtifactManifest/1";

/// The crate that owns an Element's code.
pub fn Owner_Crate(Owner: &str) -> String {
	if Owner.is_empty() { String::new() } else { format!("Library{Owner}") }
}

/// The Element/crate that compiles or imports the artifact's location.
pub fn Host(Path: &str) -> String {
	if let Some(Rest) = Path.strip_prefix("Element/") {
		return Rest
			.split('/')
			.next()
			.filter(|Each| !Each.is_empty())
			.unwrap_or("Maintain")
			.to_string();
	}

	if Path.starts_with("Target/") {
		return String::from("Runtime");
	}

	String::from("Maintain")
}

/// The storage classification of one artifact path.
pub fn Storage(Path: &str) -> &'static str {
	if Common::Profile::Layout::Build::StoreFile::Has_Selector(Path) {
		return Storage_RuntimeRedb;
	}

	if ::Generator::Provenance::Contract::Is_Build_Only(Path) {
		return Storage_BuildOnly;
	}

	Storage_CheckedIn
}

/// Whether the path is a provenance certificate JSON document.
pub fn Is_Certificate(Path: &str) -> bool {
	let Name = Path.rsplit('/').next().unwrap_or(Path);

	Name.ends_with(".certificate.json") || Name == "Certificate.json"
}
