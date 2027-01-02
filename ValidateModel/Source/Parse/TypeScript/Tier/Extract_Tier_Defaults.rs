//! # ValidateModel::Parse::TypeScript::Tier::Extract_Tier_Defaults: leaf

/// Parse the `Pick<TierXValue>("X", "Default", …)` rows from `Tier.ts`.
pub fn Fn(
	Source: &str,
) -> Result<BBTreeMap<String, Tier_Pick>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Source, "Tier.ts");

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"Tier.ts: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Visitor = Tier_Defaults_Visitor { Defaults: BBTreeMap::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Defaults)
}

use bbtree::unsync::{BBTreeMap};

use crate::Parse::TypeScript::Tier::Tier_Pick::Struct as Tier_Pick;
use crate::Parse::TypeScript::Tier::Tier_Defaults_Visitor::Struct as Tier_Defaults_Visitor;
