//! # Codegen::Sync::Registry::Route::Render: render the channel route metadata mirror as TypeScript
//!
//! ## Contract
//!
//! - `Fn(Aliases, Predicates, Tiers, Swallows) -> Type<String>`: sort the
//!   alias rows by channel, the predicate rows by prefix, the tier rows by
//!   prefix and the swallow rows by channel, so the mirror is independent of
//!   declaration order (mechanism: `sort_by`).
//! - `MUST` render through the sibling `ChannelRouteMap.ts` skeleton and the
//!   `Syntactic::TypeScript::Machine`: the alias and tier declarations are
//!   `Model::Value::Enum::Object_Spaced`, the predicate list and swallow rows
//!   are `Model::Value::Enum::Array_Inline` of `InlineArray`, and all four are
//!   patched at their OXC spans (mechanism: one `Machine::Entry::Run::Fn`
//!   call).
//! - `MUST NOT` write; the caller owns the dry-run and write decision.

/// Render the channel route metadata mirror as TypeScript.
pub fn Fn(
	Aliases:&[crate::Derive::Channel::Project::Alias::Struct],

	Predicates:&[crate::Derive::Channel::Project::Predicate::Struct],

	Tiers:&[crate::Derive::Channel::Project::Tier::Struct],

	Swallows:&[crate::Derive::Channel::Project::Swallow::Struct],
) -> Type<String> {
	let mut SortedAliases:Vec<&crate::Derive::Channel::Project::Alias::Struct> =
		Aliases.iter().collect();

	SortedAliases.sort_by(|Left, Right| Left.Channel.cmp(&Right.Channel));

	let AliasMembers:Vec<(String, Value)> = SortedAliases
		.iter()
		.map(|Each| (Each.Channel.clone(), Value::String(Each.Prefix.clone())))
		.collect();

	let mut SortedPredicates:Vec<
		&crate::Derive::Channel::Project::Predicate::Struct,
	> = Predicates.iter().collect();

	SortedPredicates.sort_by(|Left, Right| Left.Prefix.cmp(&Right.Prefix));

	let PrefixItems:Vec<Value> = SortedPredicates
		.iter()
		.map(|Each| Value::String(Each.Prefix.clone()))
		.collect();

	let mut SortedTiers:Vec<&crate::Derive::Channel::Project::Tier::Struct> =
		Tiers.iter().collect();

	SortedTiers.sort_by(|Left, Right| Left.Prefix.cmp(&Right.Prefix));

	let TierMembers:Vec<(String, Value)> = SortedTiers
		.iter()
		.map(|Each| {
			(Each.Prefix.clone(), Value::String(Each.Capability.clone()))
		})
		.collect();

	let mut SortedSwallows:Vec<
		&crate::Derive::Channel::Project::Swallow::Struct,
	> = Swallows.iter().collect();

	SortedSwallows.sort_by(|Left, Right| Left.Channel.cmp(&Right.Channel));

	let SwallowItems:Vec<Value> = SortedSwallows
		.iter()
		.map(|Each| {
			Value::InlineArray(vec![
				Value::String(Each.Channel.clone()),
				Value::String(Each.Kind.clone()),
				Value::String(Each.Owner.clone()),
			])
		})
		.collect();

	let Patches:Vec<(String, Value)> = vec![
		("ChannelRouteAlias".to_string(), Value::Object_Spaced(AliasMembers)),
		(
			"RoutePredicatePrefixes".to_string(),
			Value::Array_Inline(PrefixItems),
		),
		("ChannelRouteTier".to_string(), Value::Object_Spaced(TierMembers)),
		("ChannelRouteSwallow".to_string(), Value::Array_Inline(SwallowItems)),
	];

	let Skeleton =
		super::Constants::Template::Const.replace("__SOURCE__", super::Constants::Source::Const);

	let Rendered = Run::Fn(&Skeleton, &Patches)
		.map_err(|Each| Enum::Manifest(format!("ChannelRouteMap: {Each}")))?;

	crate::Codegen::Engine::Table::Validate::Fn(
		"ChannelRouteMap",
		&Rendered,
	)
}

use Syntactic::TypeScript::{
	Machine::Entry::Run,
	Model::Value::Enum as Value,
};

use crate::Runtime::Error::{Enum, Result::Type};
