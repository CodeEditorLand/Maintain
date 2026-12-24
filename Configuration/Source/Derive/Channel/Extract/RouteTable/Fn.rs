//! # Derive::Channel::Extract::RouteTable::Fn: Read the route metadata from one Rust module.
//!
//! ## Contract
//!
//! - `Fn`: Read the route metadata from one Rust module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Channel::Extract::RouteTable`; the parent module owns
//!   the shared contract.

use crate::Derive::Channel::Extract::RouteTable::Aliases::Fn as Aliases;
use crate::Derive::Channel::Extract::RouteTable::Const::Fn as Const;
use crate::Derive::Channel::Extract::RouteTable::Predicates::Fn as Predicates;
use crate::Derive::Channel::Extract::RouteTable::Swallows::Fn as Swallows;
use crate::Derive::Channel::Extract::RouteTable::Tiers::Fn as Tiers;
use crate::Derive::Channel::Project::{Alias, Predicate, Swallow, Tier};

/// Read the route metadata from one Rust module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, the `Route` module or its
/// `Alias`/`Predicate` constants are absent, or a row is malformed.
pub fn Fn(
	Text:&str,

	Path:&str,
) -> Result<
	(
		Vec<Alias::Struct>,
		Vec<Predicate::Struct>,
		Vec<Tier::Struct>,
		Vec<Swallow::Struct>,
	),
	Vec<String>,
> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	let Items = match Source.items.iter().find_map(|Item| {
		match Item {
			syn::Item::Mod(Value) if Value.ident == "Route" => {
				Value.content.as_ref().map(|(_, Items)| Items)
			},

			_ => None,
		}
	}) {
		Some(Value) => Value,

		None => return Err(vec![format!("{Path}: no `Route` module")]),
	};

	let AliasExpr = Const(Items, "Alias")
		.ok_or_else(|| vec![format!("{Path}: no `Route::Alias` constant")])?;

	let PredicateExpr = Const(Items, "Predicate").ok_or_else(|| {
		vec![format!("{Path}: no `Route::Predicate` constant")]
	})?;

	let TierExpr = Const(Items, "Tier")
		.ok_or_else(|| vec![format!("{Path}: no `Route::Tier` constant")])?;

	let SwallowExpr = Const(Items, "Swallow")
		.ok_or_else(|| vec![format!("{Path}: no `Route::Swallow` constant")])?;

	Ok((
		Aliases(AliasExpr, Path)?,
		Predicates(PredicateExpr, Path)?,
		Tiers(TierExpr, Path)?,
		Swallows(SwallowExpr, Path)?,
	))
}
