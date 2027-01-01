//! # DeriveChannel::Channel::Extract::RouteTable::Fn: Read the route metadata from the generated DecisionPolicy projection.
//!
//! ## Contract
//!
//! - `Fn`: reads the `ChannelRouteAlias` / `ChannelRouteTier` /
//!   `ChannelRouteSwallow` policy rows from the generated Maintain
//!   DecisionPolicy Rust projection
//!   (`Element/Mountain/Configuration/Generated/DecisionPolicy/DecisionPolicy.
//!   rs`) as `CHANNEL_ROUTE_ALIASES`, `CHANNEL_ROUTE_TIERS` and
//!   `CHANNEL_ROUTE_SWALLOWS`; `Predicate` rows still come from the Common
//!   `Route::Predicate` constant.
//! - A missing generated projection or constant is an error naming the owner
//!   (`Maintain DecisionPolicy`); no hand `Route::Alias/Tier/Swallow` table is
//!   read.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::RouteTable`; the parent
//!   module owns the shared contract.

/// Read the route metadata from the generated DecisionPolicy projection plus
/// the Common `Route::Predicate` constant.
///
/// # Errors
///
/// Returns `Err` when the generated projection is absent, a generated constant
/// is missing or a row is malformed.
pub fn Fn(
	LandRoot: &StdPath,

	Text: &str,

	Path: &str,
) -> Result<
	(
		Vec<Alias::ProjectAlias>,
		Vec<Predicate::ProjectPredicateRow>,
		Vec<Tier::ProjectTier>,
		Vec<Swallow::ProjectSwallow>,
	),
	Vec<String>,
> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	let Some(Route) = Source.items.iter().find_map(|Item| {
		match Item {
			syn::Item::Mod(Value) if Value.ident == "Route" => Some(Value),

			_ => None,
		}
	}) else {
		return Err(vec![format!("{Path}: no `Route` module")]);
	};

	let Parent = StdPath::new(Path)
		.parent()
		.map(|Each| Each.to_path_buf())
		.unwrap_or_default();

	let (Items, Directory): (Vec<syn::Item>, PathBuf) = match &Route.content {
		Some((_, Items)) => (Items.clone(), Parent),

		None => {
			let Relative =
				PathAttr(Route).unwrap_or_else(|| String::from("Route.rs"));

			let Relative = Hosted::Path::Slash::Fn(
				&Parent.join(&Relative).to_string_lossy(),
			);

			let Parsed = ParseModule(LandRoot, &Relative)?;

			(
				Parsed.items,
				StdPath::new(&Relative)
					.parent()
					.map(|Each| Each.to_path_buf())
					.unwrap_or_default(),
			)
		},
	};

	let PredicateExpr = Constant(LandRoot, &Items, &Directory, "Predicate")?
		.ok_or_else(|| {
			vec![format!("{Path}: no `Route::Predicate` constant")]
		})?;

	let Generated = "Element/Mountain/Configuration/Generated/DecisionPolicy/DecisionPolicy.rs";

	let Parsed = ParseModule(LandRoot, Generated)?;

	let AliasExpr = Const::Fn(&Parsed.items, "CHANNEL_ROUTE_ALIASES")
		.ok_or_else(|| {
			vec![format!(
				"{Generated}: no CHANNEL_ROUTE_ALIASES constant; run `Maintain DecisionPolicy`"
			)]
		})?;

	let TierExpr = Const::Fn(&Parsed.items, "CHANNEL_ROUTE_TIERS")
		.ok_or_else(|| {
			vec![format!(
				"{Generated}: no CHANNEL_ROUTE_TIERS constant; run `Maintain DecisionPolicy`"
			)]
		})?;

	let SwallowExpr = Const::Fn(&Parsed.items, "CHANNEL_ROUTE_SWALLOWS")
		.ok_or_else(|| {
			vec![format!(
				"{Generated}: no CHANNEL_ROUTE_SWALLOWS constant; run `Maintain DecisionPolicy`"
			)]
		})?;

	Ok((
		Aliases(AliasExpr, Generated)?,
		Predicates(&PredicateExpr, Path)?,
		Tiers(TierExpr, Generated)?,
		Swallows(SwallowExpr, Generated)?,
	))
}

use std::path::{Path as StdPath, PathBuf};

use crate::Channel::{
	Extract::RouteTable::{
		Aliases::Fn as Aliases,
		Const,
		Constant::Fn as Constant,
		ParseModule::Fn as ParseModule,
		PathAttr::Fn as PathAttr,
		Predicates::Fn as Predicates,
		Swallows::Fn as Swallows,
		Tiers::Fn as Tiers,
	},
	Project::{Alias, Predicate, Swallow, Tier},
};
