//! # Dependency::Provenance: the typed provenance projection of the manifest and its targets
//!
//! ## Contract
//!
//! - `Schema` is `Land.DependencyProvenance/1`.
//! - `Struct` carries the manifest digest (SHA-256 of
//!   `Manifest::Render(&Manifest::Load(Root))`) and one `Target` row per pin
//!   file with its SHA-256 and byte length.
//! - `TARGETS` lists the projected target files in a stable order.
//! - A missing target is a row with `SHA256: None` and `Bytes: None`; the
//!   projection never panics.
//! - MUST NOT write any file; provenance stays a typed in-memory value, not a
//!   new internal JSON artifact.
//!
//! ## Limits
//!
//! - Digests prove which bytes the manifest was projected against; they do not
//!   prove that the bytes agree with the manifest (that is `Drift`).
//! - Does not digest the manifest source file because the manifest is typed
//!   Rust; the canonical `Render` text is the digest input.

/// Schema tag of the typed dependency provenance projection.
pub const Schema:&str = "Land.DependencyProvenance/1";

/// One projected pin target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
	/// The short target name.
	pub Name:&'static str,

	/// The root-relative path of the target file.
	pub Path:&'static str,

	/// Lowercase SHA-256 of the target bytes, when readable.
	pub SHA256:Option<String>,

	/// Byte length of the target, when readable.
	pub Bytes:Option<u64>,
}

/// The typed provenance of the manifest and its projected targets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyProvenance {
	/// The schema tag.
	pub Schema:&'static str,

	/// Lowercase SHA-256 of the canonical manifest text.
	pub Manifest:String,

	/// One row per projected target file.
	pub Targets:Vec<Target>,
}

/// The projected target files, in a stable order.
pub const TARGETS:&[(&str, &str)] = &[
	("Cargo", "Cargo.toml"),

	("Package", "package.json"),

	("Node", ".nvmrc"),

	("RestPackage", "Element/Rest/package.json"),

	("PnpmWorkspace", "pnpm-workspace.yaml"),

	("PnpmLockfile", "pnpm-lock.yaml"),

	("Gitmodules", ".gitmodules"),

	(
		"UpstreamProduct",
		"Dependency/Microsoft/Dependency/Editor/product.json",
	),

	(
		"UpstreamPackage",
		"Dependency/Microsoft/Dependency/Editor/package.json",
	),

	("UpstreamNode", "Dependency/Microsoft/Dependency/Editor/.nvmrc"),
];

/// Digest the manifest and every projected target under `Root`.
pub fn Fn(Root:&Path) -> DependencyProvenance {
	let Manifest = Manifest::Load(Root).unwrap_or_else(|_| Manifest::Static());

	let Digest = Hosted::Digest::Bytes::Fn(Manifest::Render(&Manifest).as_bytes());

	let mut Targets:Vec<Target> = Vec::new();

	for &(Name, Relative) in TARGETS {
		let Streamed = Hosted::Digest::Stream::Read(&Root.join(Relative)).ok();
	
		let (SHA256, Length) = match Streamed {
			Some((Digest, Bytes)) => (Some(Digest), Some(Bytes)),

			None => (None, None),
		};

		Targets.push(Target {
			Name,

			Path:Relative,

			SHA256,

			Bytes:Length,
		});
	}

	DependencyProvenance {
		Schema,

		Manifest:Digest,

		Targets,
	}
}


/// Validates one Target row: Name is required.
pub fn Validate_Target(Body:&Target) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("DependencyTarget: Name is required"));
	}

	Ok(())
}

/// Canonical DependencyTarget Container kind (`Body = Target`).
Carrier::Define_Container_Kind!(
	TargetKind,
	"DependencyTarget",
	Target,
	Columns = ["Name", "Path", "SHA256", "Bytes"],
	Validate = Validate_Target
);
/// Canonical Container row for one Target.
pub type TargetContainer = Carrier::Row<TargetKind>;

impl Target {
	/// Wraps this Target row as one canonical Container row.
	pub fn As_Container(&self) -> TargetContainer {
		TargetContainer::From_Body(format!("DependencyTarget:{}", self.Name), self.clone())
	}
}

/// Validates one DependencyProvenance row: Schema is required.
pub fn Validate_DependencyProvenance(Body:&DependencyProvenance) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from("DependencyDependencyProvenance: Schema is required"));
	}

	Ok(())
}

/// Canonical DependencyDependencyProvenance Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	DependencyProvenanceKind,
	"DependencyDependencyProvenance",
	DependencyProvenance,
	Columns = ["Schema", "Manifest", "Targets"],
	Validate = Validate_DependencyProvenance
);
/// Canonical Container row for one DependencyProvenance.
pub type DependencyProvenanceContainer = Carrier::Row<DependencyProvenanceKind>;

impl DependencyProvenance {
	/// Wraps this DependencyProvenance row as one canonical Container row.
	pub fn As_Container(&self) -> DependencyProvenanceContainer {
		DependencyProvenanceContainer::From_Body(format!("DependencyDependencyProvenance:{}", self.Schema), self.clone())
	}
}

use std::path::Path;

use crate::Manifest;