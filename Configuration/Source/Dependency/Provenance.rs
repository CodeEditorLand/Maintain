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
pub struct Struct {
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
pub fn Fn(Root:&Path) -> Struct {
	let Manifest = Manifest::Load(Root).unwrap_or_else(|_| Manifest::Static());

	let Digest = Hosted::Digest::Bytes::Fn(Manifest::Render(&Manifest).as_bytes());

	let mut Targets:Vec<Target> = Vec::new();

	for &(Name, Relative) in TARGETS {
		let Bytes = std::fs::read(Root.join(Relative)).ok();

		let (SHA256, Length) = match Bytes {
			Some(Bytes) => {
				(
					Some(Hosted::Digest::Bytes::Fn(&Bytes)),

					Some(Bytes.len() as u64),
				)
			},

			None => (None, None),
		};

		Targets.push(Target {
			Name,

			Path:Relative,

			SHA256,

			Bytes:Length,
		});
	}

	Struct {
		Schema,

		Manifest:Digest,

		Targets,
	}
}

use std::path::Path;

use crate::Dependency::Manifest;
