//! # Codegen::Generator::Services::Inspect::BagKeys: the top-level key names of `CelServicesProbe`
//!
//! ## Contract
//!
//! - `Fn(Text:&str) -> Vec<String>`: the top-level key names of the
//!   `CelServicesProbe` bag in a `Services.d.ts` text.
//! - `MUST` read the committed declarations through the shared
//!   `Syntactic::TypeScript::Parse::File` boundary, never a local
//!   `oxc_parser::Parser::new`.
//!
//! ## Limits
//!
//! - Returns an empty list when the text does not parse or the bag is absent.

/// The top-level key names of the `CelServicesProbe` bag in a `Services.d.ts`
/// text.
pub fn Fn(Text:&str) -> Vec<String> { Collect(Text, true, true) }

/// The top-level non-`readonly` property names of the `CelServicesProbe` bag:
/// the declaration keys a populated accessor can assign. Method signatures are
/// not properties and are skipped.
pub fn Writable(Text:&str) -> Vec<String> { Collect(Text, false, false) }

fn Collect(
	Text:&str,

	IncludeReadonly:bool,

	IncludeMethods:bool,
) -> Vec<String> {

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,

		Text,

		"Services.d.ts",
	);

	if !Parsed.diagnostics.is_empty() {
		return Vec::new();
	}

	let mut Out = Vec::new();

	for Each in &Parsed.program.body {
		let Decl = match Each {
			Statement::TSInterfaceDeclaration(Decl) => Some(&**Decl),

			Statement::ExportDeclaration(One) => {
				match &One.declaration {
					OxcDeclaration::TSInterfaceDeclaration(Decl) => {
						Some(&**Decl)
					},

					_ => None,
				}
			},

			_ => None,
		};

		let Some(Decl) = Decl else {
			continue;
		};

		if Decl.id.name.as_str() != "CelServicesProbe" {
			continue;
		}

		for Signature in &Decl.body.body {
			let Name = match match Signature {
				TSSignature::TSPropertySignature(Signature) => {
					if !IncludeReadonly && Signature.readonly {
						continue;
					}

					&Signature.key
				},

				TSSignature::TSMethodSignature(Signature) => {
					if !IncludeMethods {
						continue;
					}

					&Signature.key
				},

				_ => continue,
			} {
				PropertyKey::StaticIdentifier(ID) => ID.name.to_string(),

				PropertyKey::StaticStringLiteral(Text) => {
					Text.value.as_str().unwrap_or_default().to_string()
				},

				PropertyKey::StringLiteral(Text) => {
					Text.value.as_str().unwrap_or_default().to_string()
				},

				_ => continue,
			};

			if !Name.is_empty() {
				Out.push(Name);
			}
		}

		break;
	}

	Out
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Declaration as OxcDeclaration,
	PropertyKey,
	Statement,
	TSSignature,
};
