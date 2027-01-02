//! # ValidateModel::Parse::Sky::Extract_Sky_Baked_Flags: leaf

/// Read the `BakedRoute` / `BakedTierShim` invariants from `astro.config.ts`.
pub fn Fn(
	Source: &str,
) -> Result<Sky_Baked_Flags, String> {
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

	let mut Visitor = Baked_Visitor { Flags: Sky_Baked_Flags::default() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Flags)
}

use crate::Parse::Sky::Sky_Baked_Flags::Struct as Sky_Baked_Flags;
use crate::Parse::Sky::Baked_Visitor::Struct as Baked_Visitor;
