//! # Derive::SkyChannel::Extract::Listen::TypeScriptExtractor::ImplVisit: `Parse::Visit<Vec<Listen::Struct>> for TypeScriptExtractor` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<Vec<Listen::Struct>> for TypeScriptExtractor``: runs
//!   the OXC listener visitor over one parsed program.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Listen::TypeScriptExtractor`;
//!   the parent module owns the shared contract.

use crate::Derive::SkyChannel::Extract::Listen::TypeScriptCollector::Struct as TypeScriptCollector;
use crate::Derive::SkyChannel::Extract::Listen::TypeScriptExtractor::Struct;
use crate::Derive::SkyChannel::Project::Listen;

impl crate::Derive::Editor::Parse::Visit::Trait<Vec<Listen::Struct>>
	for Struct<'_>
{
	fn Fn(
		&self,

		Program:&oxc_ast::ast::Program<'_>,
	) -> Result<Vec<Listen::Struct>, Vec<String>> {
		let mut Collector = TypeScriptCollector {
			Events:self.Events,

			File:self.File,

			Found:Vec::new(),
		};

		oxc_ast_visit::Visit::visit_program(&mut Collector, Program);

		Ok(Collector.Found)
	}
}
