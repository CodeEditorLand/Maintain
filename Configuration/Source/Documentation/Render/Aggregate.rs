//! # Documentation::Render::Aggregate: the cheap workspace index over per-tree outputs
//!
//! ## Contract
//!
//! - `Const`: the workspace tree's name (`aggregate`).
//! - `Input(LandRoot) -> ErrorResultType<String>`: the aggregate tree's input
//!   digest over the sorted names of every covered Element tree; content
//!   changes inside a tree do not change the index bytes, only the tree set
//!   does.
//! - `Html(Active, Targets) -> String`: the aggregate index page linking each
//!   Element's published rustdoc host
//!   (`https://rust.documentation.<element>.editor.land/`) and carrying the
//!   active rustdoc version line so `Verify` accepts the aggregate tree.
//! - `Build(LandRoot, Target, Active) -> ErrorResultType<Outcome>`: clean the
//!   aggregate `doc/` directory, write the index page through
//!   `Hosted::File::WriteChanged`, and write `_headers` through `Header::Fn`.
//! - `MUST NOT` invoke `cargo doc` for the aggregate tree: the whole-workspace
//!   aggregate is the union of the per-Element trees, so the cheap index
//!   replaces the redundant whole-workspace build.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Render`; the parent module owns the shared
//!   contract.

/// The workspace tree's name.
pub const Const: &str = "aggregate";

/// The aggregate tree's input digest over the covered Element names.
pub fn Input(LandRoot: &Path) -> ErrorResultType<String> {
	let All = ::DocumentationCore::Scope::Resolve::Fn(LandRoot, &[])?;

	let mut Parts: Vec<String> = vec!["documentation-aggregate/1".to_string()];

	for Target in All {
		if Target.Name == Const {
			continue;
		}

		Parts.push(Target.Name);
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Ok(Hosted::Stage::Digest_Parts(&Refs))
}

/// The aggregate index page linking each Element tree.
pub fn Html(Active: &str, Targets: &[DocumentationScope]) -> String {
	let mut Links = String::new();

	for Target in Targets {
		if Target.Name == Const {
			continue;
		}

		let Href = crate::Documentation::Publish::Host::Fn(&Target.Name);

		Links.push_str(&format!(
			"<li><a href=\"{}\">{}</a></li>\n",
			Hosted::HTML::Text::Fn(&Href),
			Hosted::HTML::Text::Fn(&Target.Name),
		));
	}

	let Version = Hosted::HTML::Text::Fn(Active);

	format!(
		"<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n<meta name=\"generator\" content=\"rustdoc\">\n<meta name=\"rustdoc-version\" content=\"{}\">\n<title>Land - Rust documentation</title>\n</head>\n<body>\n<h1>Land - Rust documentation</h1>\n<p>Per-Element rustdoc trees rendered with rustdoc {}.</p>\n<ul>\n{}</ul>\n</body>\n</html>\n",
		Version, Version, Links,
	)
}

/// Build the cheap aggregate index tree from the per-tree outputs.
pub fn Build(
	LandRoot: &Path,
	Target: &DocumentationScope,
	Active: &str,
) -> ErrorResultType<crate::Documentation::Render::Outcome::Struct> {
	let All = ::DocumentationCore::Scope::Resolve::Fn(LandRoot, &[])?;

	let Page = Html(Active, &All);

	crate::Documentation::Render::Clean::Fn(&Target.Directory)?;

	let Doc =
		Target.Directory.join(::DocumentationCore::Tree::Path).join("doc");

	std::fs::create_dir_all(&Doc)?;

	let Index = Doc.join("index.html");

	Hosted::File::WriteChanged::Fn(&Index, &Page)
		.map_err(|Why| RuntimeErrorEnum::IO(std::io::Error::other(Why)))?;

	let _ = Hosted::Scan::Cache::Note_Write(LandRoot, &[Index]);

	::DocumentationCore::Header::Fn(LandRoot, &Target.Directory)?;

	Ok(crate::Documentation::Render::Outcome::Struct {
		Name: Target.Name.clone(),

		Code: 0,

		Stdout: String::new(),

		Stderr: String::new(),

		Cache: Hosted::Stage::Cache_Status::Uncached,

		Why: Hosted::Stage::Why_Rebuilt::Always_Run,

		Input_Digest: String::new(),

		Output_Digest: None,

		Changed: false,
	})
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::DocumentationCore::Scope::DocumentationScope;
