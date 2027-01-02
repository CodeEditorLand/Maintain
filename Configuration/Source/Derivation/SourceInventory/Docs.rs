//! # Derivation::SourceInventory::Docs: documentation heading anchor facts
//!
//! ## Contract
//!
//! - `Facts(Path, Crate, Module, Language, Origin, Text)` scans every `//!`
//!   and `///` doc-comment line whose first non-space character after the
//!   comment marker is `#` and emits one `DocAnchor` fact per non-empty
//!   heading, keyed `Doc/<Path>` with attribute `Heading.<line:04>` and value
//!   the heading text without leading hash marks.
//! - The fact line is the 1-based heading line and the digest hashes that
//!   line; files are never modified.
//!
//! ## Limits
//!
//! - Headings only; doc links, paragraphs and rustdoc anchors are not facts.

/// Collect documentation heading anchor facts of one source file.
pub fn Facts(
	Path: &str,

	Crate: &str,

	Module: &str,

	Language: Language::Enum,

	Origin: DeclarationOrigin::Enum,

	Text: &str,
) -> Vec<FactRow::Struct> {
	let mut Out: Vec<FactRow::Struct> = Vec::new();

	let Owner = format!("Doc/{Path}");

	for (Index, Line) in Text.lines().enumerate() {
		let Trimmed = Line.trim_start();

		let Body = match Trimmed.strip_prefix("//!") {
			Some(Rest) => Rest,

			None => match Trimmed.strip_prefix("///") {
				Some(Rest) => Rest,

				None => continue,
			},
		};

		let Heading = Body.trim_start();

		if !Heading.starts_with('#') {
			continue;
		}

		let Value = Heading.trim_start_matches('#').trim();

		if Value.is_empty() {
			continue;
		}

		let Number = (Index + 1) as u64;

		Out.push(FactRow::Struct {
			Family: FactFamily::Enum::DocAnchor,
			Owner: Owner.clone(),
			Attribute: format!("Heading.{Number:04}"),
			Value: Value.to_string(),
			Path: Path.to_string(),
			Crate: Crate.to_string(),
			Module: Module.to_string(),
			Origin,
			Language,
			Line: Number,
			Digest: Paths::Line_Span_Digest(Text, Number, Number),
			Flag: false,
		});
	}

	Out
}

use Common::Ontology::Migration::Entry::DeclarationOrigin;
use Common::Ontology::Migration::Inventory::{FactFamily, FactRow, Language};

use super::Paths;
