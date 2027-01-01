//! # Derive::Registration::Extract::Extractor::ImplVisit: `Parse::Visit<Found> for Extractor` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<Found> for Extractor``: walks each top-level statement
//!   for service registrations.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Registration::Extract::Extractor`; the parent module
//!   owns the shared contract.

impl ::DeriveEditor::Editor::Parse::Visit::ParseVisit<Found>
	for ExtractExtractorRowType
{
	fn Fn(&self, Program: &ast::Program<'_>) -> Result<Found, Vec<String>> {
		let mut Out = Found { Candidate: 0, Records: Vec::new() };

		for Each in &Program.body {
			Statement(Each, &mut Out);
		}

		Ok(Out)
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Registration::Extract::{
	Extractor::ExtractExtractorRowType,
	Found::ExtractFoundRow as Found,
	Walk::Statement::Fn as Statement,
};
