//! # CodegenServices::Services::Inspect::Interfaces: the interface names declared in `Services.d.ts`
//!
//! ## Contract
//!
//! - `Fn(Text:&str) -> Vec<String>`: the interface names declared in a
//!   `Services.d.ts` text, read through `Syntactic::TypeScript::Machine::Read`.
//! - `MUST` read the committed declarations through the shared
//!   `Syntactic::TypeScript::Machine::Read` boundary, never a local
//!   `oxc_parser::Parser::new`.
//!
//! ## Limits
//!
//! - Returns an empty list when the text does not parse.

/// The interface names declared in a `Services.d.ts` text.
pub fn Fn(Text: &str) -> Vec<String> {
	match Syntactic::TypeScript::Machine::Entry::Read::Fn(Text) {
		Ok(Machine) => {
			Machine
				.Model
				.Body
				.Declarations
				.iter()
				.filter(|Each| Each.Body.Kind == Kind::Interface)
				.map(|Each| Each.Body.Name.clone())
				.collect()
		},

		Err(_) => Vec::new(),
	}
}

use Syntactic::TypeScript::Model::Declare::Kind::DeclareKindEnum as Kind;
