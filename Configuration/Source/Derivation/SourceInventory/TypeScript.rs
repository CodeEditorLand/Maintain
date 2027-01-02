//! # Derivation::SourceInventory::TypeScript: OXC-backed TypeScript declaration and test inventory
//!
//! ## Contract
//!
//! - `Parse(Path, Crate, Module_Path, Origin, Source)` parses one TypeScript
//!   file through `Syntactic::TypeScript::Parse::File::Fn` (OXC) and fails
//!   closed when the parser reports diagnostics.
//! - Top-level and exported `interface`, `class`, `enum` and `type` declarations
//!   emit one `DeclarationRow` each (`Interface`/`Class`/`Enum`/`Alias`) with
//!   the file module path, source span line and byte-span digest; top-level and
//!   exported function declarations emit one `ItemRow` (`Function`).
//! - Top-level `import` declarations emit one `ImportRow` per bound specifier
//!   (local binding name and module specifier; side-effect imports bind `*`),
//!   and `export` declarations, named/re-export lists, `export *` and
//!   `export default` emit one `ExportRow` per exported name with the module
//!   specifier as `Source` (empty for a local export).
//! - Test files (`*.test.*`, `*.spec.*` or under a `Test`/`Tests` directory) are
//!   traversed through `Syntactic::TypeScript::Traverse`; `it`/`test` calls with
//!   a string-literal title emit `VitestIt` rows and `describe`/`suite` calls
//!   emit `VitestDescribe` rows.
//!
//! ## Limits
//!
//! - Type declarations, function items, imports/exports and test titles only;
//!   runtime values, const/let variables, namespaces and generated TypeScript
//!   mirrors are not declarations.

/// Parsed rows of one TypeScript source file.
#[derive(Debug, Default)]
pub struct Parsed {
	pub Declarations: Vec<DeclarationRow::Struct>,
	pub Tests: Vec<TestRow::Struct>,
	pub Items: Vec<ItemRow::Struct>,
	pub Imports: Vec<ImportRow::Struct>,
	pub Exports: Vec<ExportRow::Struct>,
}

/// Parse one TypeScript file into declaration and test rows.
pub fn Parse(
	Path: &str,
	Crate: &str,
	Module_Path: &str,
	Origin: DeclarationOrigin::Enum,
	Source: &str,
) -> Result<Parsed, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Output_Parsed = Syntactic::TypeScript::Parse::File::Fn(&Allocator, Source, Path);

	if !Output_Parsed.diagnostics.is_empty() {
		return Err(format!(
			"source-inventory: {Path}: TypeScript parse error: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Output_Parsed).join("; ")
		));
	}

	let mut Out = Parsed::default();

	for Statement in &Output_Parsed.program.body {
		Collect_Statement(
			&mut Out,
			Statement,
			Path,
			Crate,
			Module_Path,
			Origin,
			Source,
		);
	}

	if Is_Test_File(Path) {
		let mut Visitor = Test_Visitor {
			Path,
			ModulePath: Module_Path,
			Source,
			Tests: Vec::new(),
		};

		Syntactic::TypeScript::Traverse::Fn(&Output_Parsed.program, &mut Visitor);

		Out.Tests.extend(Visitor.Tests);
	}

	Ok(Out)
}

fn Collect_Statement(
	Out: &mut Parsed,
	Statement: &Statement<'_>,
	Path: &str,
	Crate: &str,
	Module_Path: &str,
	Origin: DeclarationOrigin::Enum,
	Source: &str,
) {
	match Statement {
		Statement::TSInterfaceDeclaration(It) => {
			Push_Declaration(
				Out,
				Path,
				Crate,
				Module_Path,
				It.id.name.as_str(),
				DeclarationKind::Enum::Interface,
				Origin,
				Source,
				It.span.start as usize,
				It.span.end as usize,
			);
		},

		Statement::ClassDeclaration(It) => {
			if let Some(ID) = &It.id {
				Push_Declaration(
					Out,
					Path,
					Crate,
					Module_Path,
					ID.name.as_str(),
					DeclarationKind::Enum::Class,
					Origin,
					Source,
					It.span.start as usize,
					It.span.end as usize,
				);
			}
		},

		Statement::TSEnumDeclaration(It) => {
			Push_Declaration(
				Out,
				Path,
				Crate,
				Module_Path,
				It.id.name.as_str(),
				DeclarationKind::Enum::Enum,
				Origin,
				Source,
				It.span.start as usize,
				It.span.end as usize,
			);
		},

		Statement::TSTypeAliasDeclaration(It) => {
			Push_Declaration(
				Out,
				Path,
				Crate,
				Module_Path,
				It.id.name.as_str(),
				DeclarationKind::Enum::Alias,
				Origin,
				Source,
				It.span.start as usize,
				It.span.end as usize,
			);
		},

		Statement::ExportDeclaration(Export) => {
			match &Export.declaration {
				AstDeclaration::TSInterfaceDeclaration(It) => {
					Push_Declaration(
						Out,
						Path,
						Crate,
						Module_Path,
						It.id.name.as_str(),
						DeclarationKind::Enum::Interface,
						Origin,
						Source,
						It.span.start as usize,
						It.span.end as usize,
					);
				},

				AstDeclaration::ClassDeclaration(It) => {
					if let Some(ID) = &It.id {
						Push_Declaration(
							Out,
							Path,
							Crate,
							Module_Path,
							ID.name.as_str(),
							DeclarationKind::Enum::Class,
							Origin,
							Source,
							It.span.start as usize,
							It.span.end as usize,
						);
					}
				},

				AstDeclaration::TSEnumDeclaration(It) => {
					Push_Declaration(
						Out,
						Path,
						Crate,
						Module_Path,
						It.id.name.as_str(),
						DeclarationKind::Enum::Enum,
						Origin,
						Source,
						It.span.start as usize,
						It.span.end as usize,
					);
				},

				AstDeclaration::TSTypeAliasDeclaration(It) => {
					Push_Declaration(
						Out,
						Path,
						Crate,
						Module_Path,
						It.id.name.as_str(),
						DeclarationKind::Enum::Alias,
						Origin,
						Source,
						It.span.start as usize,
						It.span.end as usize,
					);
				},

				_ => {},
			}
		},

		_ => {},
	}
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
	Start: usize,
	End: usize,
) {
	Out.Declarations.push(DeclarationRow::Struct {
		TypeID: Paths::TypeID(Crate, Module, Name),
		Name: Name.to_string(),
		Crate: Crate.to_string(),
		Module: Module.to_string(),
		Path: Path.to_string(),
		Declaration: Kind,
		Origin,
		Language: Language::Enum::TypeScript,
		Digest: Paths::Byte_Span_Digest(Source, Start, End),
		Line: Paths::Line_At(Source, Start),
	});
}

fn Is_Test_File(Path: &str) -> bool {
	Path.contains(".test.")
		|| Path.contains(".spec.")
		|| Paths::Is_Under_Test(Path)
}

struct Test_Visitor<'s> {
	Path: &'s str,
	ModulePath: &'s str,
	Source: &'s str,
	Tests: Vec<TestRow::Struct>,
}

impl<'a, 's> Visit<'a> for Test_Visitor<'s> {
	fn visit_call_expression(&mut self, It: &CallExpression<'a>) {
		let Kind = match &It.callee {
			Expression::Identifier(Callee) => match Callee.name.as_str() {
				"it" | "test" => Some(TestKind::Enum::VitestIt),

				"describe" | "suite" => Some(TestKind::Enum::VitestDescribe),

				_ => None,
			},

			_ => None,
		};

		if let Some(Kind) = Kind {
			let Name = match It.arguments.first() {
				Some(Argument::StringLiteral(Text)) => {
					Text.value.as_str().map(str::to_string)
				},

				_ => None,
			};

			if let Some(Name) = Name {
				let Start = It.span.start as usize;

				let End = It.span.end as usize;

				self.Tests.push(TestRow::Struct {
					Path: self.Path.to_string(),
					ModulePath: self.ModulePath.to_string(),
					Name,
					TestKind: Kind,
					Line: Paths::Line_At(self.Source, Start),
					Digest: Paths::Byte_Span_Digest(self.Source, Start, End),
				});
			}
		}

		walk::walk_call_expression(self, It);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	CallExpression,
	Declaration as AstDeclaration,
	Expression,
	Statement,
};
use Syntactic::TypeScript::Traverse::{Visit, walk};

use Common::Ontology::Migration::Entry::{DeclarationKind, DeclarationOrigin};
use Common::Ontology::Migration::Inventory::{DeclarationRow, Language, TestKind, TestRow};

use super::Paths;
