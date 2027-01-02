//! # ValidateModel::Parse::TypeScript::Tier::Extract_Tier_Unions: leaf

/// Parse `export type Tier<Cap>Value = "A" | "B";` unions from `Tier.ts`.
pub fn Fn(
	Source: &str,
) -> Result<BBTreeMap<String, BBTreeSet<String>>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Source, "Tier.ts");

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"Tier.ts: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Visitor = Tier_Unions_Visitor { Unions: BBTreeMap::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Unions)
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Parse::TypeScript::Tier::Tier_Unions_Visitor::Struct as Tier_Unions_Visitor;
