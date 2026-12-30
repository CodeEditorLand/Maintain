//! # Derive::Diff::Extract::Read::Extractor::ImplVisit: `Parse::Visit<Found> for Extractor` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<Found> for Extractor``: `Parse::Visit<Found> for
//!   Extractor` implementation
//!
//! ## Limits
//!
//! - One leaf of `Derive::Diff::Extract::Read::Extractor`; the parent module
//!   owns the shared contract.

impl ::DeriveEditor::Editor::Parse::Visit::Trait<Found> for Struct {
	fn Fn(&self, Program:&ast::Program<'_>) -> Result<Found, Vec<String>> {
		let mut Out = Found { Candidate:0, Records:Vec::new() };

		for Each in &Program.body {
			Statement(Each, &mut Out);
		}

		Ok(Out)
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::{
	Diff::Extract::{
		Contract::Found::Struct as Found,
		Read::{Extractor::Struct, Statement::Fn as Statement},
	},
};

use ::DeriveEditor::Editor::Parse;
