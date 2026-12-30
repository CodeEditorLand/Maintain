//! # DeriveSkyChannel::SkyChannel::Extract::Listen::TypeScriptExtractor::ImplVisit: `Parse::Visit<Vec<Listen::Struct>> for TypeScriptExtractor` implementation
//!
//! ## Contract
//!
//! - `impl `Parse::Visit<Vec<Listen::Struct>> for TypeScriptExtractor``: runs
//!   the OXC listener visitor over one parsed program.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Listen::TypeScriptExtractor`;
//!   the parent module owns the shared contract.

impl ::DeriveEditor::Editor::Parse::Visit::Trait<Vec<Listen::Struct>> for Struct<'_> {
	fn Fn(
		&self,

		Program:&Syntactic::TypeScript::Oxc::Ast::ast::Program<'_>,
	) -> Result<Vec<Listen::Struct>, Vec<String>> {
		let mut Collector = TypeScriptCollector {
			Events:self.Events,

			File:self.File,

			Found:Vec::new(),
		};

		Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

		Ok(Collector.Found)
	}
}

use crate::SkyChannel::{
	Extract::Listen::{
		TypeScriptCollector::Struct as TypeScriptCollector,
		TypeScriptExtractor::Struct,
	},
	Project::Listen,
};
