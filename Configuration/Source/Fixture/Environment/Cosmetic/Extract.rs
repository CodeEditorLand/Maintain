//! # LibraryMaintain::Fixture::Environment::Cosmetic::Extract: collect command fact rows from one module's text
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Vec<(String, Option<u32>)>`: parses one module's TypeScript
//!   with OXC and returns the sorted command fact rows.
//!
//! ## Limits
//!
//! - Extracts command ids and their 1-based lines only; other facts are
//!   ignored.

/// Collect command fact rows from one module's text with OXC.
pub fn Fn(Text:&str) -> Vec<(String, Option<u32>)> {

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,

		Text,

		SourceType::ts(),
	);

	let mut Collector =
		Command_Collector { Text, Rows:Vec::new(), Consts:BBTreeMap::new() };

	Collector.visit_program(&Parsed.program);

	let mut Rows = Collector.Rows;

	Rows.sort();

	Rows
}

use bbtree::unsync::BBTreeMap;

use oxc_allocator::Allocator;

use oxc_ast_visit::Visit;

use oxc_span::SourceType;

use super::Command_Collector::Struct as Command_Collector;
