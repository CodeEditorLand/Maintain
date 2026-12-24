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
pub fn Fn(Text:&str) -> Vec<String> {
	let Allocator = oxc_allocator::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, "Services.d.ts");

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
			let Key = match Signature {
				TSSignature::TSPropertySignature(Signature) => &Signature.key,

				TSSignature::TSMethodSignature(Signature) => &Signature.key,

				_ => continue,
			};

			let Name = match Key {
				PropertyKey::StaticIdentifier(ID) => ID.name.to_string(),

				PropertyKey::StaticStringLiteral(Text) => {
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

use oxc_ast::ast::{
	Declaration as OxcDeclaration,
	PropertyKey,
	Statement,
	TSSignature,
};
