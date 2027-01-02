//! # Derivation::SourceInventory::TypeScript::Facts: typed TypeScript signature facts
//!
//! ## Contract
//!
//! - `Collect(Program, Path, Crate, Module_Path, Origin, Source)` walks every
//!   top-level and exported `interface`, `class`, `enum`, `type` and
//!   `function` declaration and emits one `TypeSignature` or
//!   `FunctionSignature` fact with `Owner` = the owner TypeID and `Signature`
//!   = the declaration source prefix up to the first `{` (whitespace
//!   collapsed); declarations without an identifier are skipped.
//!
//! ## Limits
//!
//! - Signatures only; base declaration/item/import/export rows stay in
//!   `Derivation::SourceInventory::TypeScript`.

/// Collect every typed signature fact of one parsed TypeScript program.
pub fn Collect(
	Program: &Program<'_>,

	Path: &str,

	Crate: &str,

	Module_Path: &str,

	Origin: DeclarationOrigin::Enum,

	Source: &str,
) -> Vec<FactRow::Struct> {
	let mut Out: Vec<FactRow::Struct> = Vec::new();

	for Statement in &Program.body {
		match Statement {
			Statement::TSInterfaceDeclaration(It) => {
				Push(
					&mut Out,
					FactFamily::Enum::TypeSignature,
					Path,
					Crate,
					Module_Path,
					It.id.name.as_str(),
					Origin,
					Source,
					It.span.start as usize,
					It.span.end as usize,
				);
			},

			Statement::ClassDeclaration(It) => {
				if let Some(ID) = &It.id {
					Push(
						&mut Out,
						FactFamily::Enum::TypeSignature,
						Path,
						Crate,
						Module_Path,
						ID.name.as_str(),
						Origin,
						Source,
						It.span.start as usize,
						It.span.end as usize,
					);
				}
			},

			Statement::TSEnumDeclaration(It) => {
				Push(
					&mut Out,
					FactFamily::Enum::TypeSignature,
					Path,
					Crate,
					Module_Path,
					It.id.name.as_str(),
					Origin,
					Source,
					It.span.start as usize,
					It.span.end as usize,
				);
			},

			Statement::TSTypeAliasDeclaration(It) => {
				Push(
					&mut Out,
					FactFamily::Enum::TypeSignature,
					Path,
					Crate,
					Module_Path,
					It.id.name.as_str(),
					Origin,
					Source,
					It.span.start as usize,
					It.span.end as usize,
				);
			},

			Statement::FunctionDeclaration(It) => {
				if let Some(ID) = &It.id {
					Push(
						&mut Out,
						FactFamily::Enum::FunctionSignature,
						Path,
						Crate,
						Module_Path,
						ID.name.as_str(),
						Origin,
						Source,
						It.span.start as usize,
						It.span.end as usize,
					);
				}
			},

			Statement::ExportDeclaration(Export) => match &Export.declaration {
				AstDeclaration::TSInterfaceDeclaration(It) => Push(
					&mut Out,
					FactFamily::Enum::TypeSignature,
					Path,
					Crate,
					Module_Path,
					It.id.name.as_str(),
					Origin,
					Source,
					It.span.start as usize,
					It.span.end as usize,
				),

				AstDeclaration::ClassDeclaration(It) => {
					if let Some(ID) = &It.id {
						Push(
							&mut Out,
							FactFamily::Enum::TypeSignature,
							Path,
							Crate,
							Module_Path,
							ID.name.as_str(),
							Origin,
							Source,
							It.span.start as usize,
							It.span.end as usize,
						);
					}
				},

				AstDeclaration::TSEnumDeclaration(It) => Push(
					&mut Out,
					FactFamily::Enum::TypeSignature,
					Path,
					Crate,
					Module_Path,
					It.id.name.as_str(),
					Origin,
					Source,
					It.span.start as usize,
					It.span.end as usize,
				),

				AstDeclaration::TSTypeAliasDeclaration(It) => Push(
					&mut Out,
					FactFamily::Enum::TypeSignature,
					Path,
					Crate,
					Module_Path,
					It.id.name.as_str(),
					Origin,
					Source,
					It.span.start as usize,
					It.span.end as usize,
				),

				AstDeclaration::FunctionDeclaration(It) => {
					if let Some(ID) = &It.id {
						Push(
							&mut Out,
							FactFamily::Enum::FunctionSignature,
							Path,
							Crate,
							Module_Path,
							ID.name.as_str(),
							Origin,
							Source,
							It.span.start as usize,
							It.span.end as usize,
						);
					}
				},

				_ => {},
			},

			_ => {},
		}
	}

	Out
}

fn Push(
	Out: &mut Vec<FactRow::Struct>,
	Family: FactFamily::Enum,
	Path: &str,
	Crate: &str,
	Module: &str,
	Name: &str,
	Origin: DeclarationOrigin::Enum,
	Source: &str,
	Start: usize,
	End: usize,
) {
	Out.push(FactRow::Struct {
		Family,
		Owner: Paths::TypeID(Crate, Module, Name),
		Attribute: String::from("Signature"),
		Value: Signature_Text(Source, Start, End),
		Path: Path.to_string(),
		Crate: Crate.to_string(),
		Module: Module.to_string(),
		Origin,
		Language: Language::Enum::TypeScript,
		Line: Paths::Line_At(Source, Start),
		Digest: Paths::Byte_Span_Digest(Source, Start, End),
		Flag: false,
	});
}

fn Signature_Text(Source: &str, Start: usize, End: usize) -> String {
	let Start = Start.min(Source.len());

	let End = End.min(Source.len()).max(Start);

	let Slice = Source.get(Start..End).unwrap_or_default();

	let Cut = match Slice.find('{') {
		Some(At) => &Slice[..At],

		None => Slice,
	};

	let Trimmed = Cut
		.trim()
		.trim_end_matches(|Each| Each == ';' || Each == '=')
		.trim();

	Trimmed.split_whitespace().collect::<Vec<&str>>().join(" ")
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Declaration as AstDeclaration,
	Program,
	Statement,
};

use Common::Ontology::Migration::Entry::DeclarationOrigin;
use Common::Ontology::Migration::Inventory::{FactFamily, FactRow, Language};

use super::super::Paths;
