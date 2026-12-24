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

use crate::Derive::Registration::Extract::Extractor::Struct;
use crate::Derive::Registration::Extract::Found::Struct as Found;
use crate::Derive::Registration::Extract::Walk::Statement::Fn as Statement;
