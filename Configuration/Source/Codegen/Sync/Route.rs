//! # Codegen::Sync::Route: the channel route mirror from Derive::Channel
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact>`: read the `Route::Alias`,
//!   `Route::Predicate`, `Route::Tier` and `Route::Swallow` constants through
//!   `Derive::Channel::Extract::RouteTable`, render `ChannelRouteMap.ts` and
//!   return its path and text.
//! - `MUST` sort the alias rows by channel, the predicate rows by prefix, the
//!   tier rows by prefix and the swallow rows by channel, so the mirror is
//!   independent of declaration order (mechanism: `sort_by`).
//! - `MUST` render through the sibling `ChannelRouteMap.ts` skeleton and the
//!   TSrc `Syntactic::TypeScript::Machine`: the alias and tier declarations are
//!   `Model::Value::Object_Spaced`, the predicate list and swallow rows are
//!   `Model::Value::Array_Inline` of `InlineArray`, and all four are patched at
//!   their OXC spans (mechanism: one `Machine::Run` call).
//! - `MUST` derive the rows from the syntax-aware extractor, never from a regex
//!   over the file text (mechanism: the one extract call).
//! - `MUST` refuse empty alias, predicate, tier or swallow sets naming the
//!   source path (mechanism: empty check mapped to `Enum::Manifest`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not resolve a channel prefix to a wire; Wind's `ChannelRoute.ts` owns
//!   that.
//! - Does not validate the TypeScript beyond `Codegen::Table::Validate`.
//!
//! Because: the route metadata is data in one Rust module, so the build can
//! render the mirror without a human running a generator.

use std::path::Path;

use Syntactic::TypeScript::{Machine, Model::Value};

use crate::Runtime::Error::{Enum, Result::Type};

/// The single source of truth for the Wind ↔ Mountain IPC channel registry.
const Source:&str = "Element/Common/Configuration/Source/IPC/Channel.rs";

/// The generated TypeScript mirror of the channel route metadata.
const Destination:&str = "Element/Wind/Source/IPC/ChannelRouteMap.ts";

/// Tracks the TypeScript template so cargo rebuilds when it changes.
const _Template_Source:&str = include_str!("ChannelRouteMap.ts");

/// Compiled `ChannelRouteMap.ts` template (Rest, build time).
const Template:&str =
	Compile::Template!("Configuration/Source/Codegen/Sync/ChannelRouteMap.ts");

/// Render the channel route metadata mirror as TypeScript.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed, either
/// metadata constant is empty, or the rendered TypeScript does not parse.
pub fn Fn(LandRoot:&Path) -> Type<super::Artefact> {
	let At = LandRoot.join(Source);

	let Text = super::Read::Fn(&At)?;

	let (Aliases, Predicates, Tiers, Swallows) =
		crate::Derive::Channel::Extract::RouteTable::Fn(&Text, Source)
			.map_err(|Each| Enum::Manifest(Each.join("; ")))?;

	if Aliases.is_empty()
		|| Predicates.is_empty()
		|| Tiers.is_empty()
		|| Swallows.is_empty()
	{
		return Err(Enum::Manifest(format!(
			"{}: no route metadata rows found",
			At.display()
		)));
	}

	Ok(super::Artefact {
		Path:LandRoot.join(Destination),
		Text:Render(&Aliases, &Predicates, &Tiers, &Swallows)?,
	})
}

/// Render the channel route metadata mirror as TypeScript.
fn Render(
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

	let Skeleton = Template.replace("__SOURCE__", Source);

	let Rendered = Machine::Run(&Skeleton, &Patches)
		.map_err(|Each| Enum::Manifest(format!("ChannelRouteMap: {Each}")))?;

	super::super::Table::Validate("ChannelRouteMap", &Rendered)
}
