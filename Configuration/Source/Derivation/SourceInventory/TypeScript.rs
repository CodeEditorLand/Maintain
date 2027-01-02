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

pub mod Facts;

/// Parsed rows of one TypeScript source file.
#[derive(Debug, Default)]
pub struct Parsed {
	pub Declarations: Vec<DeclarationRow::Struct>,
	pub Tests: Vec<TestRow::Struct>,
	pub Items: Vec<ItemRow::Struct>,
	pub Imports: Vec<ImportRow::Struct>,
	pub Exports: Vec<ExportRow::Struct>,
	pub Facts: Vec<FactRow::Struct>,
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

	Out.Facts = Facts::Collect(
		&Output_Parsed.program,
		Path,
		Crate,
		Module_Path,
		Origin,
		Source,
	);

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
			Collect_Exported_Names(
				Out,
				&Export.declaration,
				Path,
				Crate,
				Module_Path,
				Origin,
				Source,
			);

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

		Statement::FunctionDeclaration(Declared) => {
			if let Some(ID) = &Declared.id {
				Push_Item(
					Out,
					Path,
					Crate,
					Module_Path,
					ID.name.as_str(),
					ItemKind::Enum::Function,
					Origin,
					Source,
					Declared.span.start as usize,
					Declared.span.end as usize,
				);
			}
		},

		Statement::VariableDeclaration(Declared) => {
			Push_Variables(
				Out,
				Declared,
				Path,
				Crate,
				Module_Path,
				Origin,
				Source,
				false,
			);
		},

		Statement::ImportDeclaration(Declared) => {
			Collect_Import(
				Out,
				Declared,
				Path,
				Crate,
				Module_Path,
				Origin,
				Source,
			);
		},

		Statement::ExportNamedDeclaration(Declared) => {
			for Specifier in &Declared.specifiers {
				if let Some(Name) = Export_Name(&Specifier.exported) {
					Push_Export(
						Out,
						Path,
						Crate,
						Module_Path,
						Origin,
						Source,
						&Name,
						"",
						Declared.span.start as usize,
						Declared.span.end as usize,
					);
				}
			}
		},

		Statement::ExportFromDeclaration(Declared) => {
			let Specifier_Source = Declared.source.value.as_str().unwrap_or_default();

			for Specifier in &Declared.specifiers {
				if let Some(Name) = Export_Name(&Specifier.exported) {
					Push_Export(
						Out,
						Path,
						Crate,
						Module_Path,
						Origin,
						Source,
						&Name,
						Specifier_Source,
						Declared.span.start as usize,
						Declared.span.end as usize,
					);
				}
			}
		},

		Statement::ExportAllDeclaration(Declared) => {
			let Name = Declared
				.exported
				.as_ref()
				.and_then(Export_Name)
				.unwrap_or_else(|| String::from("*"));

			Push_Export(
				Out,
				Path,
				Crate,
				Module_Path,
				Origin,
				Source,
				&Name,
				Declared.source.value.as_str().unwrap_or_default(),
				Declared.span.start as usize,
				Declared.span.end as usize,
			);
		},

		Statement::ExportDefaultDeclaration(Declared) => {
			Push_Export(
				Out,
				Path,
				Crate,
				Module_Path,
				Origin,
				Source,
				"default",
				"",
				Declared.span.start as usize,
				Declared.span.end as usize,
			);
		},

		_ => {},
	}
}

fn Collect_Exported_Names(
	Out: &mut Parsed,
	Declaration: &AstDeclaration<'_>,
	Path: &str,
	Crate: &str,
	Module_Path: &str,
	Origin: DeclarationOrigin::Enum,
	Source: &str,
) {
	match Declaration {
		AstDeclaration::TSInterfaceDeclaration(It) => {
			Push_Export(
				Out,
				Path,
				Crate,
				Module_Path,
				Origin,
				Source,
				It.id.name.as_str(),
				"",
				It.span.start as usize,
				It.span.end as usize,
			);
		},

		AstDeclaration::ClassDeclaration(It) => {
			if let Some(ID) = &It.id {
				Push_Export(
					Out,
					Path,
					Crate,
					Module_Path,
					Origin,
					Source,
					ID.name.as_str(),
					"",
					It.span.start as usize,
					It.span.end as usize,
				);
			}
		},

		AstDeclaration::TSEnumDeclaration(It) => {
			Push_Export(
				Out,
				Path,
				Crate,
				Module_Path,
				Origin,
				Source,
				It.id.name.as_str(),
				"",
				It.span.start as usize,
				It.span.end as usize,
			);
		},

		AstDeclaration::TSTypeAliasDeclaration(It) => {
			Push_Export(
				Out,
				Path,
				Crate,
				Module_Path,
				Origin,
				Source,
				It.id.name.as_str(),
				"",
				It.span.start as usize,
				It.span.end as usize,
			);
		},

		AstDeclaration::FunctionDeclaration(It) => {
			if let Some(ID) = &It.id {
				Push_Item(
					Out,
					Path,
					Crate,
					Module_Path,
					ID.name.as_str(),
					ItemKind::Enum::Function,
					Origin,
					Source,
					It.span.start as usize,
					It.span.end as usize,
				);

				Push_Export(
					Out,
					Path,
					Crate,
					Module_Path,
					Origin,
					Source,
					ID.name.as_str(),
					"",
					It.span.start as usize,
					It.span.end as usize,
				);
			}
		},

		AstDeclaration::VariableDeclaration(It) => {
			Push_Variables(
				Out,
				It,
				Path,
				Crate,
				Module_Path,
				Origin,
				Source,
				true,
			);
		},

		_ => {},
	}
}

fn Collect_Import(
	Out: &mut Parsed,
	Declared: &ImportDeclaration<'_>,
	Path: &str,
	Crate: &str,
	Module_Path: &str,
	Origin: DeclarationOrigin::Enum,
	Source: &str,
) {
	let Specifier_Source = Declared.source.value.as_str().unwrap_or_default().to_string();

	let Start = Declared.span.start as usize;

	let End = Declared.span.end as usize;

	let mut Bound = false;

	if let Some(Specifiers) = &Declared.specifiers {
		for Specifier in Specifiers {
			let Name = match Specifier {
				ImportDeclarationSpecifier::ImportSpecifier(Each) => {
					Each.local.name.as_str()
				},

				ImportDeclarationSpecifier::ImportDefaultSpecifier(Each) => {
					Each.local.name.as_str()
				},

				ImportDeclarationSpecifier::ImportNamespaceSpecifier(Each) => {
					Each.local.name.as_str()
				},
			};

			Push_Import(
				Out,
				Path,
				Crate,
				Module_Path,
				Origin,
				Source,
				Name,
				&Specifier_Source,
				Start,
				End,
			);

			Bound = true;
		}
	}

	if !Bound {
		Push_Import(
			Out,
			Path,
			Crate,
			Module_Path,
			Origin,
			Source,
			"*",
			&Specifier_Source,
			Start,
			End,
		);
	}
}

fn Export_Name(Name: &ModuleExportName<'_>) -> Option<String> {
	match Name {
		ModuleExportName::IdentifierName(Each) => Some(Each.name.as_str().to_string()),

		ModuleExportName::IdentifierReference(Each) => Some(Each.name.as_str().to_string()),

		ModuleExportName::StringLiteral(Each) => Each.value.as_str().map(str::to_string),
	}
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
	Start: usize,
	End: usize,
) {
	Out.Items.push(ItemRow::Struct {
		TypeID: Paths::TypeID(Crate, Module, Name),
		Name: Name.to_string(),
		Crate: Crate.to_string(),
		Module: Module.to_string(),
		Path: Path.to_string(),
		Item: Kind,
		Origin,
		Language: Language::Enum::TypeScript,
		Digest: Paths::Byte_Span_Digest(Source, Start, End),
		Line: Paths::Line_At(Source, Start),
	});
}

fn Push_Variables(
	Out: &mut Parsed,
	Declared: &VariableDeclaration<'_>,
	Path: &str,
	Crate: &str,
	Module: &str,
	Origin: DeclarationOrigin::Enum,
	Source: &str,
	Export: bool,
) {
	let Kind = match Declared.kind {
		VariableDeclarationKind::Const => ItemKind::Enum::Const,

		_ => ItemKind::Enum::Variable,
	};

	for Declarator in &Declared.declarations {
		let BindingPattern::BindingIdentifier(ID) = &Declarator.id else {
			continue;
		};

		let Name = ID.name.as_str();

		let Start = Declarator.span.start as usize;

		let End = Declarator.span.end as usize;

		Push_Item(
			Out,
			Path,
			Crate,
			Module,
			Name,
			Kind,
			Origin,
			Source,
			Start,
			End,
		);

		if Export {
			Push_Export(
				Out,
				Path,
				Crate,
				Module,
				Origin,
				Source,
				Name,
				"",
				Start,
				End,
			);
		}
	}
}

fn Push_Import(
	Out: &mut Parsed,
	Path: &str,
	Crate: &str,
	Module: &str,
	Origin: DeclarationOrigin::Enum,
	Source_Text: &str,
	Name: &str,
	Specifier_Source: &str,
	Start: usize,
	End: usize,
) {
	Out.Imports.push(ImportRow::Struct {
		Path: Path.to_string(),
		Crate: Crate.to_string(),
		Module: Module.to_string(),
		Language: Language::Enum::TypeScript,
		Origin,
		Name: Name.to_string(),
		Source: Specifier_Source.to_string(),
		Line: Paths::Line_At(Source_Text, Start),
		Digest: Paths::Byte_Span_Digest(Source_Text, Start, End),
	});
}

fn Push_Export(
	Out: &mut Parsed,
	Path: &str,
	Crate: &str,
	Module: &str,
	Origin: DeclarationOrigin::Enum,
	Source_Text: &str,
	Name: &str,
	Export_Source: &str,
	Start: usize,
	End: usize,
) {
	Out.Exports.push(ExportRow::Struct {
		Path: Path.to_string(),
		Crate: Crate.to_string(),
		Module: Module.to_string(),
		Language: Language::Enum::TypeScript,
		Origin,
		Name: Name.to_string(),
		Source: Export_Source.to_string(),
		Line: Paths::Line_At(Source_Text, Start),
		Digest: Paths::Byte_Span_Digest(Source_Text, Start, End),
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
	BindingPattern,
	CallExpression,
	Declaration as AstDeclaration,
	Expression,
	ImportDeclaration,
	ImportDeclarationSpecifier,
	ModuleExportName,
	Statement,
	VariableDeclaration,
	VariableDeclarationKind,
};
use Syntactic::TypeScript::Traverse::{Visit, walk};

use Common::Ontology::Migration::Entry::{DeclarationKind, DeclarationOrigin};
use Common::Ontology::Migration::Inventory::{
	DeclarationRow,
	ExportRow,
	FactRow,
	ImportRow,
	ItemKind,
	ItemRow,
	Language,
	TestKind,
	TestRow,
};

use super::Paths;
