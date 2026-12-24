//! # Derive::Diff::Extract::Read::Extractor::ImplVisit: `Parse::Visit<Found> for Extractor` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<Found> for Extractor``: `Parse::Visit<Found> for Extractor` implementation
//!
//! ## Limits
//!
//! - One leaf of `Derive::Diff::Extract::Read::Extractor`; the parent module owns the shared contract.

impl crate::Derive::Editor::Parse::Visit::Trait<Found> for Struct {
	fn Fn(&self, Program:&ast::Program<'_>) -> Result<Found, Vec<String>> {
		let mut Out = Found { Candidate:0, Records:Vec::new() };

		for Each in &Program.body {
			Statement(Each, &mut Out);
		}

		Ok(Out)
	}
}

use oxc_ast::ast;

use crate::Derive::Editor::Parse;

use crate::Derive::Diff::Extract::Read::Extractor::Struct;

use crate::Derive::Diff::Extract::Contract::Found::Struct as Found;

use crate::Derive::Diff::Extract::Read::Statement::Fn as Statement;
