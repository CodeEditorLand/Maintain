//! # Documentation::Publish::Manifest: one tree's typed static publish metadata
//!
//! ## Contract
//!
//! - `Schema`: `land.documentation.publish/1`.
//! - `Struct`: one tree's publish manifest: schema, tree name, base URL,
//!   root-relative doc directory, `_headers` text and digest, sorted file
//!   inventory (`Path`, `SHA256`, `Bytes`), typed `_headers` cache policy
//!   (`Cache_Policy`), `Files_Digest`, aggregate index links (`Name`, `URL`)
//!   and the content-addressed `Cache_Key`.
//! - `Fn(LandRoot, Target) -> Result<Struct, String>`: builds the manifest from
//!   the tree's own `Documentation/Rust/doc` directory through
//!   `Hosted::Digest::Tree::Manifest`/`Directory`, `Hosted::Digest::Bytes` and
//!   `Hosted::Digest::File`; validates the `_headers` cache policy through
//!   `Cache_Policy::From_Headers` and the base/link hosts through
//!   `Host::Validate`; aggregate links come from `Scope::Resolve` and
//!   `Host::Fn`.
//! - `Cache_Key(&Struct) -> String`: canonical digest over schema, tree, base
//!   URL, directory, headers digest, cache policy, files digest and link rows.
//!
//! ## Limits
//!
//! - One tree only: never merges per-Element trees and never touches cargo
//!   target directories; the inventory is the published `doc/` tree only.

/// Schema tag of one static publish manifest.
pub const Schema: &str = "land.documentation.publish/1";

/// One published file row.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct File_Row {
	/// Forward-slashed path below the tree's `doc/` directory.
	pub Path: String,

	/// Lowercase SHA-256 hex of the file bytes.
	pub SHA256: String,

	/// File length in bytes.
	pub Bytes: u64,
}

/// One aggregate index link row.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Link_Row {
	/// Element tree name.
	pub Name: String,

	/// Published base URL of the Element tree.
	pub URL: String,
}

/// One tree's typed static publish manifest.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Schema tag (`Schema`).
	pub Schema: String,

	/// Tree name (`aggregate` or the Element name).
	pub Tree: String,

	/// Published base URL for this tree.
	pub Base_URL: String,

	/// Root-relative `doc/` directory of this tree.
	pub Directory: String,

	/// Exact Cloudflare Pages `_headers` policy text.
	pub Headers: String,

	/// SHA-256 of `Headers`.
	pub Headers_Digest: String,

	/// Typed cache-control policy projected from `Headers`.
	pub Cache_Policy: Cache_Policy::Struct,

	/// Sorted published file inventory.
	pub Files: Vec<File_Row>,

	/// SHA-256 of the tree's canonical manifest bytes.
	pub Files_Digest: String,

	/// Aggregate index links; empty for an Element tree.
	pub Links: Vec<Link_Row>,

	/// Content-addressed publish cache key over this manifest.
	pub Cache_Key: String,
}

/// Canonical content-addressed key over one manifest's fields.
pub fn Cache_Key(Manifest: &Struct) -> String {
	let mut Parts: Vec<String> = vec![
		"documentation-publish-cache/1".to_string(),
		Manifest.Schema.clone(),
		Manifest.Tree.clone(),
		Manifest.Base_URL.clone(),
		Manifest.Directory.clone(),
		Manifest.Headers_Digest.clone(),
		Manifest.Cache_Policy.HTML.clone(),
		Manifest.Cache_Policy.Immutable.clone(),
		Manifest.Cache_Policy.Immutable_Paths.join(","),
		Manifest.Files_Digest.clone(),
	];

	for Link in &Manifest.Links {
		Parts.push(format!("{}={}", Link.Name, Link.URL));
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

/// Build one tree's typed static publish manifest.
pub fn Fn(
	LandRoot: &Path,
	Target: &DocumentationScope,
) -> Result<Struct, String> {
	let Doc =
		Target.Directory.join(::DocumentationCore::Tree::Path).join("doc");

	let Headers = std::fs::read_to_string(Doc.join("_headers"))
		.map_err(|Why| format!("_headers: {Why}"))?;

	let Headers_Digest = Hosted::Digest::Bytes::Fn(Headers.as_bytes());

	let Cache_Policy =
		crate::Documentation::Publish::Cache_Policy::From_Headers(&Headers)
			.map_err(|Why| format!("_headers: {Why}"))?;

	let (Files_Digest, _) = Hosted::Digest::Tree::Directory(&Doc)
		.map_err(|Why| format!("doc tree: {Why}"))?;

	let Manifest_Bytes = Hosted::Digest::Tree::Manifest(&Doc)
		.map_err(|Why| format!("doc manifest: {Why}"))?;

	let Rows = Hosted::Digest::Tree::Parse_Manifest(&Manifest_Bytes)
		.map_err(|Why| format!("doc manifest: {Why}"))?;

	let mut Files: Vec<File_Row> = Vec::with_capacity(Rows.len());

	for (Path, SHA256) in Rows {
		let Bytes = std::fs::metadata(Doc.join(&Path))
			.map_err(|Why| format!("{Path}: {Why}"))?
			.len();

		Files.push(File_Row { Path, SHA256, Bytes });
	}

	let Links: Vec<Link_Row> = match Target.Name
		== crate::Documentation::Render::Aggregate::Const
	{
		true => {
			let All = ::DocumentationCore::Scope::Resolve::Fn(LandRoot, &[])
				.map_err(|Why| Why.to_string())?;

			All.iter()
				.filter(|Each| {
					Each.Name != crate::Documentation::Render::Aggregate::Const
				})
				.map(|Each| {
					Link_Row {
						Name: Each.Name.clone(),

						URL: crate::Documentation::Publish::Host::Fn(
							&Each.Name,
						),
					}
				})
				.collect()
		},

		false => Vec::new(),
	};

	for Link in &Links {
		crate::Documentation::Publish::Host::Validate(&Link.Name, &Link.URL)?;
	}

	let Base_URL = crate::Documentation::Publish::Host::Fn(&Target.Name);

	crate::Documentation::Publish::Host::Validate(&Target.Name, &Base_URL)?;

	let mut Manifest = Struct {
		Schema: Schema.to_string(),

		Tree: Target.Name.clone(),

		Base_URL,

		Directory: crate::Documentation::Render::Location::Fn(LandRoot, Target),

		Headers,

		Headers_Digest,

		Cache_Policy,

		Files,

		Files_Digest,

		Links,

		Cache_Key: String::new(),
	};

	Manifest.Cache_Key = Cache_Key(&Manifest);

	Ok(Manifest)
}

use std::path::Path;

use ::DocumentationCore::Scope::DocumentationScope;

use crate::Documentation::Publish::Cache_Policy;
