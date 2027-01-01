//! # Documentation::Render::Item: per-item rustdoc page cache keyed by semantic source digest
//!
//! ## Contract
//!
//! - `Schema`: the typed item-index tag `land.documentation-item/1`.
//! - `Row { Page, Source_Digest, Content_Digest }`: one rendered page row: the
//!   forward-slashed page path below the tree's `doc` directory, the semantic
//!   digest of the source file the page maps to, and the SHA-256 of the page
//!   bytes.
//! - `Index`: one crate's item index stored through `Hosted::Cache::Manager` in
//!   the Element's own target-dir cache root, namespace
//!   `maintain-documentation-item`, name `<tree>.<crate>`, source digest the
//!   crate's semantic digest.
//! - `Valid_Index(Element, Target_Name, Index) -> bool`: whether one decoded
//!   index matches that tree/target and carries well-formed rows: strictly
//!   ascending target HTML/JSON pages with safe forward-slash relative paths
//!   and canonical SHA-256 source/content digests. `Previous` and `Render::Gc`
//!   share this one validity owner.
//! - `Pages(Element, Crate) -> Vec<String>`: every HTML/JSON page below
//!   `doc/<crate>` and `doc/src/<crate>` plus a top-level `doc/<crate>.json`
//!   rustdoc JSON output when present, sorted and deduplicated.
//! - `Source_Files(Element, Crate, Page) -> Vec<PathBuf>`: candidate source
//!   files for one page, most specific first: source-view pages map by path,
//!   item pages map by module directory to the module source file, and a
//!   crate-root item maps to the crate root file.
//! - `Source_Digest(Element, Crate, Page, Crate_Digest) -> String`: SHA-256 of
//!   the first existing candidate source file, or the crate semantic digest
//!   when no candidate resolves so a page is never keyed on a partial input.
//! - `Sync(Element, Crate, Crate_Digest) -> ErrorResultType<Stats>`: walk the
//!   crate's rendered HTML pages, compare each page's content and source digest
//!   with the previous item index row, store changed page bytes as
//!   content-addressed objects in the same per-target-dir manager, write the
//!   new index, and report `Pages`/`Reused`/`Changed`.
//! - `MUST` keep every item entry and page object inside the Element's own
//!   `Documentation/Rust/debug/doc-cache` target-dir; nothing is shared across
//!   Elements and nothing is published.
//! - `MUST` treat item cache I/O as best effort; a cache failure never fails a
//!   rendered crate.
//!
//! ## Limits
//!
//! - Rustdoc renders a crate as a unit: this leaf records and reuses page bytes
//!   (HTML/JSON) per item and keys them by semantic source digest; it does not
//!   selectively invoke rustdoc for one item.
//! - Source mapping is a resolution over the Element's module file layout; an
//!   unresolved page falls back to the crate digest.
//! - A cached page is only restored through the crate-level verified cache in
//!   `Render::Crate`; item rows are a semantic change index, not a second
//!   authority for correctness.

/// Semantic generator identity of the per-item page index; bump when item
/// page mapping semantics change (never on an unrelated package-version bump).
pub const Generator: &str = "Maintain.Documentation.Item@1";

/// Schema tag of one crate's item index.
pub const Schema: &str = "land.documentation-item/1";

/// One cached item page row.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Row {
	/// Forward-slashed page path relative to the tree's `doc` directory.
	pub Page: String,

	/// Semantic source digest of the source file the page maps to.
	pub Source_Digest: String,

	/// Content-addressed SHA-256 of the page bytes.
	pub Content_Digest: String,
}

/// One crate's item index.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Index {
	/// Schema tag (`Schema`).
	pub Schema: String,

	/// Element tree name.
	pub Tree: String,

	/// Crate name.
	pub Crate: String,

	/// Page rows sorted by `Page`.
	pub Rows: Vec<Row>,
}

/// Counts from one item cache sync.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
	/// Pages inspected.
	pub Pages: usize,

	/// Pages whose source and content digests matched the previous index.
	pub Reused: usize,

	/// Pages stored because they were new or changed.
	pub Changed: usize,
}

/// The forward-slashed HTML/JSON page paths of one crate below the tree's
/// `doc`.
pub fn Pages(
	Element: &DocumentationScope,
	Crate: &Crate::Target,
) -> Vec<String> {
	let Doc = Element.Directory.join(Tree::Path).join("doc");

	let mut Out: Vec<String> = Vec::new();

	let Crate_Json = format!("{}.json", Crate.Name);

	if Doc.join(&Crate_Json).is_file() {
		Out.push(Crate_Json);
	}

	for Sub in [Crate.Name.clone(), format!("src/{}", Crate.Name)] {
		let Root = Doc.join(&Sub);

		if !Root.is_dir() {
			continue;
		}

		for File in
			Hosted::Walk::FilesAnySkipping::Fn(&Root, &["html", "json"], &[])
		{
			if let Ok(Relative) = File.strip_prefix(&Doc) {
				let Parts: Vec<String> = Relative
					.components()
					.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
					.collect();

				Out.push(Parts.join("/"));
			}
		}
	}

	Out.sort();

	Out.dedup();

	Out
}

/// Candidate source files for one page, most specific first.
pub fn Source_Files(
	Element: &DocumentationScope,
	Crate: &Crate::Target,
	Page: &str,
) -> Vec<PathBuf> {
	let Source_Root = Element.Directory.join(Crate.Source_Root());

	let mut Out: Vec<PathBuf> = Vec::new();

	let Source_Prefix = format!("src/{}/", Crate.Name);

	if let Some(Rest) = Page.strip_prefix(&Source_Prefix) {
		let File = Rest.strip_suffix(".html").unwrap_or(Rest);

		Out.push(Source_Root.join(File));

		return Out;
	}

	let Crate_Prefix = format!("{}/", Crate.Name);

	let Some(Rest) = Page.strip_prefix(&Crate_Prefix) else {
		return Out;
	};

	let Parent = match Rest.rsplit_once('/') {
		Some((Parent, _)) => Parent,

		None => {
			Out.push(Element.Directory.join(&Crate.Root));

			return Out;
		},
	};

	Out.push(Source_Root.join(format!("{Parent}.rs")));

	Out.push(Source_Root.join(Parent).join("Mod.rs"));

	Out.push(Source_Root.join(Parent).join("mod.rs"));

	Out
}

/// Semantic source digest of one page: the first existing candidate source
/// file's SHA-256, or the crate digest when no candidate exists.
pub fn Source_Digest(
	Element: &DocumentationScope,
	Crate: &Crate::Target,
	Page: &str,
	Crate_Digest: &str,
) -> String {
	for At in Source_Files(Element, Crate, Page) {
		if At.is_file() {
			if let Ok(Digest) = Hosted::Digest::File::Fn(&At) {
				return Digest;
			}
		}
	}

	Crate_Digest.to_string()
}

/// Whether one decoded item index matches this tree/target and carries
/// well-formed rows for that target's HTML/JSON pages.
pub(crate) fn Valid_Index(
	Element: &str,
	Target_Name: &str,
	Index: &Index,
) -> bool {
	let Crate_Json = format!("{Target_Name}.json");

	let Crate_Prefix = format!("{Target_Name}/");

	let Source_Prefix = format!("src/{Target_Name}/");

	Index.Schema == Schema
		&& Index.Tree.as_str() == Element
		&& Index.Crate.as_str() == Target_Name
		&& Index.Rows.windows(2).all(|Pair| Pair[0].Page < Pair[1].Page)
		&& Index.Rows.iter().all(|Row| {
			let Page_Valid = !Row.Page.is_empty()
				&& !Row.Page.starts_with('/')
				&& !Row.Page.contains('\\')
				&& !Row.Page.contains(':')
				&& !Row.Page.contains('\0')
				&& Row.Page.split('/').all(|Part| {
					!Part.is_empty() && Part != "." && Part != ".."
				})
				&& (Row.Page.as_str() == Crate_Json.as_str()
					|| Row.Page.starts_with(Crate_Prefix.as_str())
					|| Row.Page.starts_with(Source_Prefix.as_str()))
				&& (Row.Page.ends_with(".html") || Row.Page.ends_with(".json"));

			Page_Valid
				&& Hosted::Digest::Is_Canonical::Fn(&Row.Source_Digest)
				&& Hosted::Digest::Is_Canonical::Fn(&Row.Content_Digest)
		})
}

/// Synchronize one rendered crate's item index with its current pages.
pub fn Sync(
	Element: &DocumentationScope,
	Crate: &Crate::Target,
	Crate_Digest: &str,
) -> ErrorResultType<Stats> {
	let Manager = Crate::Manager(Element);

	let Previous = Previous(&Manager, Element, Crate);

	let Doc = Element.Directory.join(Tree::Path).join("doc");

	let mut Rows: Vec<Row> = Vec::new();

	let mut Stats = Stats::default();

	for Page in Pages(Element, Crate) {
		let At = Doc.join(&Page);

		let Ok(Bytes) = std::fs::read(&At) else {
			continue;
		};

		let Content_Digest = Hosted::Digest::Bytes::Fn(&Bytes);

		let Source_Digest = Source_Digest(Element, Crate, &Page, Crate_Digest);

		let Reused = Previous
			.as_ref()
			.and_then(|Index| Index.Rows.iter().find(|Each| Each.Page == Page))
			.is_some_and(|Each| {
				Each.Source_Digest == Source_Digest
					&& Each.Content_Digest == Content_Digest
			});

		if Reused {
			Stats.Reused += 1;
		} else {
			let _ = Hosted::Stage::Cache::Store_Object(
				&Manager,
				&Content_Digest,
				&Bytes,
			);

			Stats.Changed += 1;
		}

		Stats.Pages += 1;

		Rows.push(Row { Page, Source_Digest, Content_Digest });
	}

	Rows.sort_by(|A, B| A.Page.cmp(&B.Page));

	if let Ok(Key) = Key(Element, Crate, Crate_Digest) {
		let Index = Index {
			Schema: Schema.to_string(),

			Tree: Element.Name.clone(),

			Crate: Crate.Name.clone(),

			Rows,
		};

		let _ = Manager.Write(&Key, &Index);
	}

	Ok(Stats)
}

fn Key(
	Element: &DocumentationScope,
	Crate: &Crate::Target,
	Crate_Digest: &str,
) -> Result<Hosted::Cache::Key::Key, String> {
	Hosted::Cache::Key::Key::Of(
		"maintain-documentation-item",
		&format!("{}.{}", Element.Name, Crate.Name),
		Generator,
		Crate_Digest,
	)
}

fn Previous(
	Manager: &Hosted::Cache::Manager::Manager,
	Element: &DocumentationScope,
	Crate: &Crate::Target,
) -> Option<Index> {
	let Name = format!("{}.{}", Element.Name, Crate.Name);

	Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-documentation-item"
				&& Entry.Name == Name
		})
		.and_then(|Entry| serde_json::from_value::<Index>(Entry.Payload).ok())
		.filter(|Index| Valid_Index(&Element.Name, &Crate.Name, Index))
}

use std::path::PathBuf;

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::DocumentationCore::{Scope::DocumentationScope, Tree};

use crate::Documentation::Render::Crate;
