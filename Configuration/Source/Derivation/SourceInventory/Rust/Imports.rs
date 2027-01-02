//! # Derivation::SourceInventory::Rust::Imports: syn-backed Rust use and extern-crate import/export facts
//!
//! ## Contract
//!
//! - `Use(Declared, Path, Crate, Module, Origin, Source_Text)` flattens one
//!   `syn::ItemUse` tree into one `ImportRow` per bound leaf: `Name` is the
//!   local binding (alias or identifier), `Source` is the full imported path and
//!   a glob binds `*`. A non-inherited visibility (e.g. `pub use`) also emits
//!   one `ExportRow` per leaf with the same `Name` and `Source`.
//! - `Extern(Declared, ...)` emits one `ImportRow` for `extern crate` with the
//!   alias or crate name as `Name` and the crate name as `Source`.
//! - Import/export digests hash the declaration line span and lines are the
//!   1-based statement start line.
//!
//! ## Limits
//!
//! - Path spelling only; module resolution and item collection stay with
//!   `Derivation::SourceInventory::Rust`.

/// Flatten one `use` item into import rows and public re-export rows.
pub fn Use(
	Declared: &syn::ItemUse,

	Path: &str,

	Crate: &str,

	Module: &str,

	Origin: DeclarationOrigin::Enum,

	Source_Text: &str,
) -> (Vec<ImportRow::Struct>, Vec<ExportRow::Struct>) {
	let (Start, End) = super::Span_Lines(Declared.span());

	let Digest = Paths::Line_Span_Digest(Source_Text, Start, End);

	let mut Leaves: Vec<(String, String)> = Vec::new();

	Flatten(&Declared.tree, String::new(), &mut Leaves);

	let ReExport = !matches!(Declared.vis, syn::Visibility::Inherited);

	let mut Imports: Vec<ImportRow::Struct> = Vec::new();

	let mut Exports: Vec<ExportRow::Struct> = Vec::new();

	for (Name, Source) in Leaves {
		Imports.push(ImportRow::Struct {
			Path: Path.to_string(),
			Crate: Crate.to_string(),
			Module: Module.to_string(),
			Language: Language::Enum::Rust,
			Origin,
			Name: Name.clone(),
			Source: Source.clone(),
			Line: Start,
			Digest: Digest.clone(),
		});

		if ReExport {
			Exports.push(ExportRow::Struct {
				Path: Path.to_string(),
				Crate: Crate.to_string(),
				Module: Module.to_string(),
				Language: Language::Enum::Rust,
				Origin,
				Name,
				Source,
				Line: Start,
				Digest: Digest.clone(),
			});
		}
	}

	(Imports, Exports)
}

/// Emit one import row for one `extern crate` item.
pub fn Extern(
	Declared: &syn::ItemExternCrate,

	Path: &str,

	Crate: &str,

	Module: &str,

	Origin: DeclarationOrigin::Enum,

	Source_Text: &str,
) -> ImportRow::Struct {
	let (Start, End) = super::Span_Lines(Declared.span());

	let Crate_Name = Declared.ident.to_string();

	let Name = Declared
		.rename
		.as_ref()
		.map(|(_, Each)| Each.to_string())
		.unwrap_or_else(|| Crate_Name.clone());

	ImportRow::Struct {
		Path: Path.to_string(),
		Crate: Crate.to_string(),
		Module: Module.to_string(),
		Language: Language::Enum::Rust,
		Origin,
		Name,
		Source: Crate_Name,
		Line: Start,
		Digest: Paths::Line_Span_Digest(Source_Text, Start, End),
	}
}

fn Flatten(Tree: &syn::UseTree, Prefix: String, Out: &mut Vec<(String, String)>) {
	match Tree {
		syn::UseTree::Path(Each) => {
			let Ident = Each.ident.to_string();

			let Next = match Prefix.is_empty() {
				true => Ident,

				false => format!("{Prefix}::{Ident}"),
			};

			Flatten(&Each.tree, Next, Out);
		},

		syn::UseTree::Name(Each) => {
			let Ident = Each.ident.to_string();

			let Source = match Prefix.is_empty() {
				true => Ident.clone(),

				false => format!("{Prefix}::{Ident}"),
			};

			Out.push((Ident, Source));
		},

		syn::UseTree::Rename(Each) => {
			let Ident = Each.ident.to_string();

			let Source = match Prefix.is_empty() {
				true => Ident,

				false => format!("{Prefix}::{Ident}"),
			};

			Out.push((Each.rename.to_string(), Source));
		},

		syn::UseTree::Glob(_) => {
			Out.push((String::from("*"), Prefix));
		},

		syn::UseTree::Group(Each) => {
			for Item in &Each.items {
				Flatten(Item, Prefix.clone(), Out);
			}
		},
	}
}

use syn::spanned::Spanned;

use Common::Ontology::Migration::Entry::DeclarationOrigin;
use Common::Ontology::Migration::Inventory::{ExportRow, ImportRow, Language};

use super::super::Paths;
