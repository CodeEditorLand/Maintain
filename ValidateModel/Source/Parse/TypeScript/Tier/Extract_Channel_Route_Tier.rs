//! # ValidateModel::Parse::TypeScript::Tier::Extract_Channel_Route_Tier: leaf

/// Parse `ChannelRouteTier` prefix → capability name from `ChannelRouteMap.ts`.
pub fn Fn(
	Source: &str,
) -> Result<BBTreeMap<String, String>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Source,
		"ChannelRouteMap.ts",
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"ChannelRouteMap.ts: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Visitor = Channel_Route_Visitor { Routes: BBTreeMap::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Routes)
}

use bbtree::unsync::{BBTreeMap};

use crate::Parse::TypeScript::Tier::Channel_Route_Visitor::Struct as Channel_Route_Visitor;
