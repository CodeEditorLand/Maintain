//! # Documentation::Publish::Verify: prove one tree's publish layout, headers and hashes
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Target, Expected) -> Result<Manifest, String>`: builds the
//!   tree's publish manifest and proves:
//!   - layout: the aggregate tree owns the Land-root `Documentation/Rust/doc`
//!     directory, an Element tree under `Element/<Name>` owns
//!     `Element/<Name>/Documentation/Rust/doc` and never the aggregate doc
//!     directory; no cache artifact (`doc-cache`, `.land-cache`, `debug/`) is in
//!     the publish inventory; `index.html` and `_headers` are present;
//!   - headers: the manifest `_headers` text equals `Policy::Fn` and its digest;
//!   - hashes: every inventory row re-hashes through `Hosted::Digest::File` to
//!     the recorded SHA-256 and byte length, `Files_Digest` equals the current
//!     tree digest and `Cache_Key` matches the manifest fields;
//!   - aggregate links: the manifest links every covered Element host and the
//!     aggregate `index.html` contains every link URL; non-aggregate trees carry
//!     no links;
//!   - when `Expected` is supplied, every manifest field matches the recorded
//!     publish manifest (a changed file, header, host, link or key fails).
//!
//! ## Limits
//!
//! - Reads only; one tree per call; never merges trees or touches cargo target
//!   directories.

/// Verify one tree's publish manifest and compare it with an expected manifest.
pub fn Fn(
	LandRoot:&Path,
	Target:&Scope::Struct,
	Expected:Option<&Manifest::Struct>,
) -> Result<Manifest::Struct, String> {
	let Manifest = Manifest::Fn(LandRoot, Target)?;

	let Doc = Target
		.Directory
		.join(crate::Documentation::Tree::Path)
		.join("doc");

	if Target.Name == crate::Documentation::Render::Aggregate::Const {
		if Target.Directory != LandRoot {
			return Err("aggregate tree directory is not the Land root".to_string());
		}
	} else if let Ok(Relative) = Target.Directory.strip_prefix(LandRoot) {
		let Parts:Vec<String> = Relative
			.components()
			.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
			.collect();

		if Parts.first().map(String::as_str) == Some("Element") {
			if Parts.len() != 2 || Parts[1] != Target.Name {
				return Err(format!(
					"element tree layout mismatch: {}",
					Manifest.Directory
				));
			}

			if Doc == LandRoot.join(crate::Documentation::Tree::Path).join("doc") {
				return Err(
					"element tree merged into aggregate doc directory".to_string(),
				);
			}
		}
	}

	let Wanted = crate::Documentation::Policy::Fn(LandRoot)
		.map_err(|Why| format!("policy: {Why}"))?;

	if Manifest.Headers != Wanted {
		return Err("_headers: not the current policy".to_string());
	}

	if Manifest.Headers_Digest != Hosted::Digest::Bytes::Fn(Wanted.as_bytes()) {
		return Err("_headers digest mismatch".to_string());
	}

	if !Manifest.Files.iter().any(|Each| Each.Path == "index.html") {
		return Err("index.html missing from publish manifest".to_string());
	}

	if !Manifest.Files.iter().any(|Each| Each.Path == "_headers") {
		return Err("_headers missing from publish manifest".to_string());
	}

	for Row in &Manifest.Files {
		if Row.Path.contains("doc-cache")
			|| Row.Path.contains(".land-cache")
			|| Row.Path.starts_with("debug/")
		{
			return Err(format!("cache artifact in publish tree: {}", Row.Path));
		}

		let At = Doc.join(&Row.Path);

		let (SHA256, Bytes) = Hosted::Digest::File::Fn(&At)
			.map_err(|Why| format!("{}: {Why}", Row.Path))?;

		if SHA256 != Row.SHA256 || Bytes != Row.Bytes {
			return Err(format!("digest mismatch: {}", Row.Path));
		}
	}

	let (Files_Digest, _) = Hosted::Digest::Tree::Directory(&Doc)
		.map_err(|Why| format!("doc tree: {Why}"))?;

	if Files_Digest != Manifest.Files_Digest {
		return Err("files digest mismatch".to_string());
	}

	if Manifest.Cache_Key != Manifest::Cache_Key(&Manifest) {
		return Err("cache key mismatch".to_string());
	}

	if Target.Name == crate::Documentation::Render::Aggregate::Const {
		let Index = std::fs::read_to_string(Doc.join("index.html"))
			.map_err(|Why| format!("index.html: {Why}"))?;

		let All = crate::Documentation::Scope::Resolve::Fn(LandRoot, &[])
			.map_err(|Why| Why.to_string())?;

		let Covered:Vec<&crate::Documentation::Scope::Struct> = All
			.iter()
			.filter(|Each| Each.Name != crate::Documentation::Render::Aggregate::Const)
			.collect();

		if Manifest.Links.len() != Covered.len() {
			return Err("aggregate link count mismatch".to_string());
		}

		for Each in Covered {
			let URL = crate::Documentation::Publish::Host::Fn(&Each.Name);

			if !Manifest
				.Links
				.iter()
				.any(|Link| Link.Name == Each.Name && Link.URL == URL)
			{
				return Err(format!("aggregate link missing: {}", Each.Name));
			}

			if !Index.contains(&URL) {
				return Err(format!("aggregate index missing link: {URL}"));
			}
		}
	} else if !Manifest.Links.is_empty() {
		return Err("non-aggregate tree carries links".to_string());
	}

	if let Some(Expected) = Expected {
		if Expected.Schema != Manifest.Schema
			|| Expected.Tree != Manifest.Tree
			|| Expected.Base_URL != Manifest.Base_URL
			|| Expected.Directory != Manifest.Directory
			|| Expected.Headers != Manifest.Headers
			|| Expected.Headers_Digest != Manifest.Headers_Digest
			|| Expected.Files != Manifest.Files
			|| Expected.Files_Digest != Manifest.Files_Digest
			|| Expected.Links != Manifest.Links
			|| Expected.Cache_Key != Manifest.Cache_Key
		{
			return Err(format!("publish manifest changed for {}", Target.Name));
		}
	}

	Ok(Manifest)
}

use std::path::Path;

use crate::Documentation::Publish::Manifest;
use crate::Documentation::Scope;
