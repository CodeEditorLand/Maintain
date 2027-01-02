//! # Derivation::SourceInventory::Rust: syn-backed Rust file, module, declaration and test inventory
//!
//! ## Contract
//!
//! - `Parse(Path, Crate, Module_Path, Origin, Source, Known_Files)` parses one
//!   Rust file through `syn::parse_file` (fail closed on a parse error), walks
//!   every item and inline module, resolves out-of-line module targets
//!   (including `#[path = "..."]`) against the scanned file set, and emits one
//!   `ModuleRow` per inline/out-of-line/macro-generated module, one
//!   `DeclarationRow` per struct/enum/trait/type alias/union and per declaration
//!   macro, one `ItemRow` per non-test function/const/static item, one
//!   `ImportRow`/`ExportRow` per `use`/`extern crate` binding (public
//!   re-exports included), and one `TestRow` per `#[test]` function (including
//!   macro-generated tests).
//! - Item-position declaration macros are expanded through the typed
//!   `Rust::Macros` contract table; an unknown `Define_*` macro or a malformed
//!   contract argument is refused; other item macros are expression/
//!   implementation macros and produce no inventory rows.
//! - Declaration and test digests hash the declaration source line span; module
//!   rows keep the owning file path, parent module, full module path, inline
//!   flag, out-of-line target and 1-based declaration line.
//!
//! ## Limits
//!
//! - Rust item/module/type declarations only; docs, comments and function
//!   bodies do not declare inventory types.

pub mod Facts;

pub mod Imports;

pub mod Macros;

/// Parsed rows of one Rust source file.
#[derive(Debug, Default)]
pub struct Parsed {
	pub Modules: Vec<ModuleRow::Struct>,
	pub Declarations: Vec<DeclarationRow::Struct>,
	pub Tests: Vec<TestRow::Struct>,
	pub Items: Vec<ItemRow::Struct>,
	pub Imports: Vec<ImportRow::Struct>,
	pub Exports: Vec<ExportRow::Struct>,
	pub Facts: Vec<FactRow::Struct>,
}

/// Parse one Rust file into module, declaration and test rows.
pub fn Parse(
	Path: &str,

	Crate: &str,

	Module_Path: &str,

	Origin: DeclarationOrigin::Enum,

	Source: &str,

	Known_Files: &BBTreeSet<String>,
) -> Result<Parsed, String> {
	let File = syn::parse_file(Source).map_err(|Why| {
		format!("source-inventory: {Path}: Rust parse error: {Why}")
	})?;

	let mut Out = Parsed::default();

	Collect_Items(
		&mut Out,
		&File.items,
		Path,
		Crate,
		Module_Path,
		Origin,
		Source,
		Known_Files,
		&[],
	)?;

	Out.Facts = Facts::Collect(&File, Path, Crate, Module_Path, Origin, Source);

	Ok(Out)
}

fn Collect_Items(
	Out: &mut Parsed,
	Items: &[syn::Item],
	Path: &str,
	Crate: &str,
	Module: &str,
	Origin: DeclarationOrigin::Enum,
	Source: &str,
	Known_Files: &BBTreeSet<String>,
	Inline: &[String],
) -> Result<(), String> {
	for Item in Items {
		match Item {
			syn::Item::Struct(Declared) => {
				Push_Declaration(
					Out,
					Path,
					Crate,
					Module,
					&Declared.ident.to_string(),
					DeclarationKind::Enum::Struct,
					Origin,
					Source,
					Declared.span(),
				);
			},

			syn::Item::Union(Declared) => {
				Push_Declaration(
					Out,
					Path,
					Crate,
					Module,
					&Declared.ident.to_string(),
					DeclarationKind::Enum::Struct,
					Origin,
					Source,
					Declared.span(),
				);
			},

			syn::Item::Enum(Declared) => {
				Push_Declaration(
					Out,
					Path,
					Crate,
					Module,
					&Declared.ident.to_string(),
					DeclarationKind::Enum::Enum,
					Origin,
					Source,
					Declared.span(),
				);
			},

			syn::Item::Trait(Declared) => {
				Push_Declaration(
					Out,
					Path,
					Crate,
					Module,
					&Declared.ident.to_string(),
					DeclarationKind::Enum::Trait,
					Origin,
					Source,
					Declared.span(),
				);
			},

			syn::Item::TraitAlias(Declared) => {
				Push_Declaration(
					Out,
					Path,
					Crate,
					Module,
					&Declared.ident.to_string(),
					DeclarationKind::Enum::Trait,
					Origin,
					Source,
					Declared.span(),
				);
			},

			syn::Item::Type(Declared) => {
				Push_Declaration(
					Out,
					Path,
					Crate,
					Module,
					&Declared.ident.to_string(),
					DeclarationKind::Enum::Alias,
					Origin,
					Source,
					Declared.span(),
				);
			},

			syn::Item::Fn(Declared) => {
				if let Some(TestKind) = Test_Kind(&Declared.attrs) {
					let (Start, End) = Span_Lines(Declared.span());

					Out.Tests.push(TestRow::Struct {
						Path: Path.to_string(),
						ModulePath: Module.to_string(),
						Name: Declared.sig.ident.to_string(),
						TestKind,
						Line: Start,
						Digest: Paths::Line_Span_Digest(Source, Start, End),
					});
				} else {
					Push_Item(
						Out,
						Path,
						Crate,
						Module,
						&Declared.sig.ident.to_string(),
						ItemKind::Enum::Function,
						Origin,
						Source,
						Declared.span(),
					);
				}
			},

			syn::Item::Const(Declared) => {
				Push_Item(
					Out,
					Path,
					Crate,
					Module,
					&Declared.ident.to_string(),
					ItemKind::Enum::Const,
					Origin,
					Source,
					Declared.span(),
				);
			},

			syn::Item::Static(Declared) => {
				Push_Item(
					Out,
					Path,
					Crate,
					Module,
					&Declared.ident.to_string(),
					ItemKind::Enum::Static,
					Origin,
					Source,
					Declared.span(),
				);
			},

			syn::Item::Use(Declared) => {
				let (Import_Rows, Export_Rows) = Imports::Use(
					Declared,
					Path,
					Crate,
					Module,
					Origin,
					Source,
				);

				Out.Imports.extend(Import_Rows);

				Out.Exports.extend(Export_Rows);
			},

			syn::Item::ExternCrate(Declared) => {
				Out.Imports.push(Imports::Extern(
					Declared,
					Path,
					Crate,
					Module,
					Origin,
					Source,
				));
			},

			syn::Item::Mod(Declared) => {
				let Name = Declared.ident.to_string();

				let Module_Path = Paths::Join_Segment(Module, &Name);

				let (Start, End) = Span_Lines(Declared.span());

				if let Some((_, Inner)) = &Declared.content {
					Out.Modules.push(ModuleRow::Struct {
						Path: Path.to_string(),
						ParentModule: Module.to_string(),
						Name: Name.clone(),
						ModulePath: Module_Path.clone(),
						Inline: true,
						Target: None,
						Origin,
						Line: Start,
					});

					let mut Next_Inline = Inline.to_vec();

					Next_Inline.push(Name);

					Collect_Items(
						Out,
						Inner,
						Path,
						Crate,
						&Module_Path,
						Origin,
						Source,
						Known_Files,
						&Next_Inline,
					)?;
				} else {
					let Target = Resolve_Target(
						Path,
						Module,
						Declared,
						Known_Files,
						Inline,
					)?;

					Out.Modules.push(ModuleRow::Struct {
						Path: Path.to_string(),
						ParentModule: Module.to_string(),
						Name,
						ModulePath: Module_Path,
						Inline: false,
						Target: Some(Target),
						Origin,
						Line: Start,
					});
				}
			},

			syn::Item::Macro(Declared) => {
				let Some(Segment) = Declared.mac.path.segments.last() else {
					continue;
				};

				let Macro_Name = Segment.ident.to_string();

				if Macro_Name == "macro_rules" {
					continue;
				}

				let (Start, End) = Span_Lines(Declared.span());

				let Generated = Macros::Expand(
					&Macro_Name,
					&Macros::Args {
						Path,
						Crate,
						Module,
						Origin,
						Source,
						Start_Line: Start,
						End_Line: End,
						Tokens: &Declared.mac.tokens,
					},
				)?;

				Out.Modules.extend(Generated.Modules);

				Out.Declarations.extend(Generated.Declarations);

				Out.Tests.extend(Generated.Tests);
			},

			_ => {},
		}
	}

	Ok(())
}

fn Push_Item(
	Out: &mut Parsed,
	Path: &str,
	Crate: &str,
	Module: &str,
	Name: &str,
	Kind: ItemKind::Enum,
	Origin: DeclarationOrigin::Enum,
	Source: &str,
	Span: proc_macro2::Span,
) {
	let (Start, End) = Span_Lines(Span);

	Out.Items.push(ItemRow::Struct {
		TypeID: Paths::TypeID(Crate, Module, Name),
		Name: Name.to_string(),
		Crate: Crate.to_string(),
		Module: Module.to_string(),
		Path: Path.to_string(),
		Item: Kind,
		Origin,
		Language: Language::Enum::Rust,
		Digest: Paths::Line_Span_Digest(Source, Start, End),
		Line: Start,
	});
}

fn Push_Declaration(
	Out: &mut Parsed,
	Path: &str,
	Crate: &str,
	Module: &str,
	Name: &str,
	Kind: DeclarationKind::Enum,
	Origin: DeclarationOrigin::Enum,
	Source: &str,
	Span: proc_macro2::Span,
) {
	let (Start, End) = Span_Lines(Span);

	Out.Declarations.push(DeclarationRow::Struct {
		TypeID: Paths::TypeID(Crate, Module, Name),
		Name: Name.to_string(),
		Crate: Crate.to_string(),
		Module: Module.to_string(),
		Path: Path.to_string(),
		Declaration: Kind,
		Origin,
		Language: Language::Enum::Rust,
		Digest: Paths::Line_Span_Digest(Source, Start, End),
		Line: Start,
	});
}

fn Span_Lines(Span: proc_macro2::Span) -> (u64, u64) {
	let Start = Span.start().line.max(1) as u64;

	let End = (Span.end().line.max(1) as u64).max(Start);

	(Start, End)
}

fn Test_Kind(Attrs: &[syn::Attribute]) -> Option<TestKind::Enum> {
	for Attr in Attrs {
		let Name = Attr.path().segments.last()?.ident.to_string();

		if Name == "test" {
			return Some(TestKind::Enum::TestFn);
		}

		if Name == "test_case" || Name == "rstest" {
			return Some(TestKind::Enum::DeclareTest);
		}
	}

	None
}

fn Path_Attribute(Module: &syn::ItemMod) -> Option<String> {
	for Attr in &Module.attrs {
		if !Attr.path().is_ident("path") {
			continue;
		}

		if let syn::Meta::NameValue(Pair) = &Attr.meta {
			if let syn::Expr::Lit(Literal) = &Pair.value {
				if let syn::Lit::Str(Text) = &Literal.lit {
					return Some(Text.value());
				}
			}
		}
	}

	None
}

fn Resolve_Target(
	Path: &str,
	Module: &str,
	Declared: &syn::ItemMod,
	Known_Files: &BBTreeSet<String>,
	Inline: &[String],
) -> Result<String, String> {
	let File_Dir = match Path.rsplit_once('/') {
		Some((Head, _)) => Head.to_string(),

		None => String::new(),
	};

	let File_Name = match Path.rsplit_once('/') {
		Some((_, Tail)) => Tail.to_string(),

		None => Path.to_string(),
	};

	let Stem = File_Name
		.strip_suffix(".rs")
		.unwrap_or(&File_Name)
		.to_string();

	let Name = Declared.ident.to_string();

	if let Some(Attribute) = Path_Attribute(Declared) {
		let Root_Dir = if Module.is_empty() || File_Name == "mod.rs" {
			File_Dir.clone()
		} else {
			Paths::Resolve_Relative(&File_Dir, &Stem)
		};

		let Base = if Inline.is_empty() {
			File_Dir.clone()
		} else {
			Paths::Resolve_Relative(&Root_Dir, &Inline.join("/"))
		};

		let Target = Paths::Resolve_Relative(&Base, &Attribute);

		if !Known_Files.contains(Target.as_str()) {
			return Err(format!(
				"source-inventory: {Path}: module `{Name}` path attribute `{Attribute}` targets missing file `{Target}`"
			));
		}

		return Ok(Target);
	}

	let Base = if Module.is_empty() || File_Name == "mod.rs" {
		File_Dir.clone()
	} else {
		Paths::Resolve_Relative(&File_Dir, &Stem)
	};

	let Base = if Inline.is_empty() {
		Base
	} else {
		Paths::Resolve_Relative(&Base, &Inline.join("/"))
	};

	let Flat = Paths::Resolve_Relative(&Base, &format!("{Name}.rs"));

	let Nested = Paths::Resolve_Relative(&Base, &format!("{Name}/mod.rs"));

	let Has_Flat = Known_Files.contains(Flat.as_str());

	let Has_Nested = Known_Files.contains(Nested.as_str());

	match (Has_Flat, Has_Nested) {
		(true, false) => Ok(Flat),

		(false, true) => Ok(Nested),

		(true, true) => Err(format!(
			"source-inventory: {Path}: module `{Name}` resolves to both `{Flat}` and `{Nested}`"
		)),

		(false, false) => Err(format!(
			"source-inventory: {Path}: module `{Name}` has no target file `{Flat}` or `{Nested}`"
		)),
	}
}

use bbtree::unsync::BBTreeSet;

use syn::spanned::Spanned;

use Common::Ontology::Migration::Entry::{DeclarationKind, DeclarationOrigin};
use Common::Ontology::Migration::Inventory::{
	DeclarationRow,
	ExportRow,
	FactRow,
	ImportRow,
	ItemKind,
	ItemRow,
	Language,
	ModuleRow,
	TestKind,
	TestRow,
};

use super::Paths;
