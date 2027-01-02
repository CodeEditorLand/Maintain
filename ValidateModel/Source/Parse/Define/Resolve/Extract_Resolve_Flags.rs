//! # ValidateModel::Parse::Define::Resolve::Extract_Resolve_Flags: leaf

/// Read the `ResolveDefines` invariants from `Defines.ts` AST nodes.
pub fn Fn(Source: &str) -> Result<Resolve_Flags, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Source,
		"Defines.ts",
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"Defines.ts: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Visitor = Resolve_Visitor { Flags: Resolve_Flags::default() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Flags)
}

use crate::Parse::Define::Resolve::Resolve_Flags::Struct as Resolve_Flags;
use crate::Parse::Define::Resolve::Resolve_Visitor::Struct as Resolve_Visitor;
