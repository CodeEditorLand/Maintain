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
//! - `MUST` render through the sibling `ChannelRouteMap.ts` template compiled
//!   by `Compile::Template!`, substituting `__SOURCE__`, `__ALIAS__`,
//!   `__PREFIXES__`, `__TIER__` and `__SWALLOW__` (mechanism: one
//!   `Hosted::Template::Apply` call).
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

	let AliasMembers:Vec<String> = SortedAliases
		.iter()
		.map(|Each| {
			Hosted::TS::Property::Fn(
				&Each.Channel,

				&Hosted::TS::Quote::Fn(&Each.Prefix),
			)
		})
		.collect();

	let mut SortedPredicates:Vec<
		&crate::Derive::Channel::Project::Predicate::Struct,

	> = Predicates.iter().collect();

	SortedPredicates.sort_by(|Left, Right| Left.Prefix.cmp(&Right.Prefix));

	let PrefixItems:Vec<String> = SortedPredicates
		.iter()
		.map(|Each| Hosted::TS::Quote::Fn(&Each.Prefix))
		.collect();

	let mut SortedTiers:Vec<&crate::Derive::Channel::Project::Tier::Struct> =
		Tiers.iter().collect();

	SortedTiers.sort_by(|Left, Right| Left.Prefix.cmp(&Right.Prefix));

	let TierMembers:Vec<String> = SortedTiers
		.iter()
		.map(|Each| {
			Hosted::TS::Property::Fn(
				&Each.Prefix,

				&Hosted::TS::Quote::Fn(&Each.Capability),
			)
		})
		.collect();

	let mut SortedSwallows:Vec<
		&crate::Derive::Channel::Project::Swallow::Struct,

	> = Swallows.iter().collect();

	SortedSwallows.sort_by(|Left, Right| Left.Channel.cmp(&Right.Channel));

	let SwallowItems:Vec<String> = SortedSwallows
		.iter()
		.map(|Each| {
			Hosted::TS::InlineArray::Fn(&[
				Hosted::TS::Quote::Fn(&Each.Channel),

				Hosted::TS::Quote::Fn(&Each.Kind),

				Hosted::TS::Quote::Fn(&Each.Owner),
			])
		})
		.collect();

	let Alias_Text = Hosted::TS::Object_Spaced::Fn(&AliasMembers);

	let Prefix_Text = Hosted::TS::Array_Spaced::Fn(&PrefixItems);

	let Tier_Text = Hosted::TS::Object_Spaced::Fn(&TierMembers);

	let Swallow_Text = Hosted::TS::Array_Spaced::Fn(&SwallowItems);

	let Rendered = Hosted::Template::Apply::Fn(
		Template,

		&[
			("__SOURCE__", Source),

			("__ALIAS__", &Alias_Text),

			("__PREFIXES__", &Prefix_Text),

			("__TIER__", &Tier_Text),

			("__SWALLOW__", &Swallow_Text),
		],
	);

	super::super::Table::Validate("ChannelRouteMap", &Rendered)
}
