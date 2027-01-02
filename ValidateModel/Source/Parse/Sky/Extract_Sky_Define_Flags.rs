//! # ValidateModel::Parse::Sky::Extract_Sky_Define_Flags: leaf

/// Read the `define: { ... }` flags of `astro.config.ts`; `None` when the
/// block is absent.
pub fn Fn(
	Source: &str,
) -> Result<Option<Sky_Define_Flags>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Source,
		"astro.config.ts",
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"astro.config.ts: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Visitor = Define_Block_Finder { Flags: None };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Flags)
}

use crate::Parse::Sky::Sky_Define_Flags::Struct as Sky_Define_Flags;
use crate::Parse::Sky::Define_Block_Finder::Struct as Define_Block_Finder;
