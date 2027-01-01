//! # DeriveSkyChannel::SkyChannel::Extract::Listen::TypeScriptExtractor::ImplVisit: `Parse::Visit<Vec<Listen::ProjectListen>> for TypeScriptExtractor` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<Vec<Listen::ProjectListen>> for TypeScriptExtractor``:
//!   runs the OXC listener visitor over one parsed program.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveSkyChannel::SkyChannel::Extract::Listen::TypeScriptExtractor`; the
//!   parent module owns the shared contract.

impl
	::DeriveEditor::Editor::Parse::Visit::ParseVisit<Vec<Listen::ProjectListen>>
	for ListenTypeScriptExtractor<'_>
{
	fn Fn(
		&self,

		Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'_>,
	) -> Result<Vec<Listen::ProjectListen>, Vec<String>> {
		let mut Collector = TypeScriptCollector {
			Events: self.Events,

			File: self.File,

			Found: Vec::new(),
		};

		Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

		Ok(Collector.Found)
	}
}

use crate::SkyChannel::{
	Extract::Listen::{
		TypeScriptCollector::ListenTypeScriptCollector as TypeScriptCollector,
		TypeScriptExtractor::ListenTypeScriptExtractor,
	},
	Project::Listen,
};
