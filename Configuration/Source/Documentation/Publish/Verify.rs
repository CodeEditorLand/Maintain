//! # Documentation::Publish::Verify: prove one tree's publish layout, headers and hashes
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Target, Expected) -> Result<Manifest, String>`: builds the
//!   tree's publish manifest and proves:
//!   - layout: the aggregate tree owns the Land-root `Documentation/Rust/doc`
//!     directory, an Element tree under `Element/<Name>` owns
//!     `Element/<Name>/Documentation/Rust/doc` and never the aggregate doc
//!     directory; no cache artifact (`doc-cache`, `.land-cache`, `debug/`) is
//!     in the publish inventory; `index.html` and `_headers` are present;
//!   - headers: the manifest `_headers` text equals `Policy::Fn` and its
//!     digest; the typed `Cache_Policy` projection validates CORS,
//!     frame-ancestor CSP, `! X-Frame-Options`, revalidating HTML and immutable
//!     static/search-index cache rules and matches the manifest;
//!   - host: `Base_URL` and every aggregate link URL match `Host::Validate`
//!     (`rust.documentation.editor.land` and per-Element
//!     `rust.documentation.<element>.editor.land` on `editor.land`);
//!   - hashes: every inventory row re-hashes through `Hosted::Digest::File` to
//!     the recorded SHA-256 and byte length, `Files_Digest` equals the current
//!     tree digest, the inventory is sorted/unique and non-empty, and
//!     `Cache_Key` matches the manifest fields;
//!   - shared metadata: an Element tree under `Element/<Name>` with crate
//!     targets must have complete shared rustdoc metadata
//!     (`Render::Crate::Shared_Complete`);
//!   - aggregate links: the manifest links every covered Element host and the
//!     aggregate `index.html` contains every link URL; non-aggregate trees
//!     carry no links;
//!   - when `Expected` is supplied, every manifest field matches the recorded
//!     publish manifest (a changed file, header, host, link or key fails).
//!
//! ## Limits
//!
//! - Reads only; one tree per call; never merges trees or touches cargo target
//!   directories.

/// Verify one tree's publish manifest and compare it with an expected manifest.
pub fn Fn(
	LandRoot: &Path,
	Target: &DocumentationScope,
	Expected: Option<&Manifest::Struct>,
) -> Result<Manifest::Struct, String> {
	let Manifest = Manifest::Fn(LandRoot, Target)?;

	if Manifest.Schema != Manifest::Schema {
		return Err("publish manifest schema mismatch".to_string());
	}

	if Manifest.Tree != Target.Name {
		return Err("publish manifest tree mismatch".to_string());
	}

	crate::Documentation::Publish::Host::Validate(
		&Target.Name,
		&Manifest.Base_URL,
	)?;

	let Doc =
		Target.Directory.join(::DocumentationCore::Tree::Path).join("doc");

	if Target.Name == crate::Documentation::Render::Aggregate::Const {
		if Target.Directory != LandRoot {
			return Err(
				"aggregate tree directory is not the Land root".to_string()
			);
		}

		if Manifest.Directory != "Documentation/Rust/doc" {
			return Err(format!(
				"aggregate publish directory mismatch: {}",
				Manifest.Directory
			));
		}
	} else if let Ok(Relative) = Target.Directory.strip_prefix(LandRoot) {
		let Parts: Vec<String> = Relative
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

			if Doc == LandRoot.join(::DocumentationCore::Tree::Path).join("doc")
			{
				return Err("element tree merged into aggregate doc directory"
					.to_string());
			}

			let Expected_Directory =
				format!("Element/{}/Documentation/Rust/doc", Target.Name);

			if Manifest.Directory != Expected_Directory {
				return Err(format!(
					"element publish directory mismatch: {}",
					Manifest.Directory
				));
			}

			let Targets =
				crate::Documentation::Render::Crate::Targets(&Target.Directory)
					.map_err(|Why| Why.to_string())?;

			if !Targets.is_empty()
				&& !crate::Documentation::Render::Crate::Shared_Complete(Target)
			{
				return Err("shared rustdoc metadata incomplete".to_string());
			}
		}
	}

	let Wanted = ::DocumentationCore::Policy::Fn(LandRoot)
		.map_err(|Why| format!("policy: {Why}"))?;

	if Manifest.Headers != Wanted {
		return Err("_headers: not the current policy".to_string());
	}

	if Manifest.Headers_Digest != Hosted::Digest::Bytes::Fn(Wanted.as_bytes()) {
		return Err("_headers digest mismatch".to_string());
	}

	let Cache_Policy =
		crate::Documentation::Publish::Cache_Policy::From_Headers(
			&Manifest.Headers,
		)?;

	if Cache_Policy != Manifest.Cache_Policy {
		return Err("_headers cache policy mismatch".to_string());
	}

	if !Manifest.Files.iter().any(|Each| Each.Path == "index.html") {
		return Err("index.html missing from publish manifest".to_string());
	}

	if !Manifest.Files.iter().any(|Each| Each.Path == "_headers") {
		return Err("_headers missing from publish manifest".to_string());
	}

	if Manifest.Files.is_empty() {
		return Err("publish inventory empty".to_string());
	}

	for Window in Manifest.Files.windows(2) {
		if Window[0].Path >= Window[1].Path {
			return Err(format!(
				"publish inventory not sorted or unique: {}",
				Window[1].Path
			));
		}
	}

	for Row in &Manifest.Files {
		if Row.Path.contains("doc-cache")
			|| Row.Path.contains(".land-cache")
			|| Row.Path.starts_with("debug/")
		{
			return Err(format!(
				"cache artifact in publish tree: {}",
				Row.Path
			));
		}

		let At = Doc.join(&Row.Path);

		let (SHA256, Bytes) = Hosted::Scan::File::Digest(&At)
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

		let All = ::DocumentationCore::Scope::Resolve::Fn(LandRoot, &[])
			.map_err(|Why| Why.to_string())?;

		let Covered: Vec<&::DocumentationCore::Scope::DocumentationScope> = All
			.iter()
			.filter(|Each| {
				Each.Name != crate::Documentation::Render::Aggregate::Const
			})
			.collect();

		if Manifest.Links.len() != Covered.len() {
			return Err("aggregate link count mismatch".to_string());
		}

		for Each in Covered {
			let URL = crate::Documentation::Publish::Host::Fn(&Each.Name);

			crate::Documentation::Publish::Host::Validate(&Each.Name, &URL)?;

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

		for Link in &Manifest.Links {
			crate::Documentation::Publish::Host::Validate(
				&Link.Name, &Link.URL,
			)?;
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
			|| Expected.Cache_Policy != Manifest.Cache_Policy
			|| Expected.Files != Manifest.Files
			|| Expected.Files_Digest != Manifest.Files_Digest
			|| Expected.Links != Manifest.Links
			|| Expected.Cache_Key != Manifest.Cache_Key
		{
			return Err(format!(
				"publish manifest changed for {}",
				Target.Name
			));
		}
	}

	Ok(Manifest)
}

use std::path::Path;

use ::DocumentationCore::Scope::DocumentationScope;

use crate::Documentation::Publish::Manifest;
