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

use std::path::{Path as StdPath, PathBuf};

use crate::Derive::Channel::Extract::RouteTable::Aliases::Fn as Aliases;
use crate::Derive::Channel::Extract::RouteTable::Const::Fn as Const;
use crate::Derive::Channel::Extract::RouteTable::Constant::Fn as Constant;
use crate::Derive::Channel::Extract::RouteTable::ParseModule::Fn as ParseModule;
use crate::Derive::Channel::Extract::RouteTable::PathAttr::Fn as PathAttr;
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
	LandRoot:&StdPath,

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

	let Route = Source.items.iter().find_map(|Item| {
		match Item {
			syn::Item::Mod(Value) if Value.ident == "Route" => Some(Value),

			_ => None,
		}
	});

	let Some(Route) = Route else {
		return Err(vec![format!("{Path}: no `Route` module")]);
	};

	let Parent = StdPath::new(Path)
		.parent()
		.map(|Each| Each.to_path_buf())
		.unwrap_or_default();

	let (Items, Directory): (Vec<syn::Item>, PathBuf) = match &Route.content {
		Some((_, Items)) => (Items.clone(), Parent),

		None => {
			let Relative = PathAttr(Route).unwrap_or_else(|| String::from("Route.rs"));

			let Relative = Parent.join(&Relative).to_string_lossy().replace('\\', "/");

			let Parsed = ParseModule(LandRoot, &Relative)?;

			let Directory = StdPath::new(&Relative)
				.parent()
				.map(|Each| Each.to_path_buf())
				.unwrap_or_default();

			(Parsed.items, Directory)
		},
	};

	let AliasExpr = Constant(LandRoot, &Items, &Directory, "Alias")?
		.ok_or_else(|| vec![format!("{Path}: no `Route::Alias` constant")])?;

	let PredicateExpr = Constant(LandRoot, &Items, &Directory, "Predicate")?
		.ok_or_else(|| {
			vec![format!("{Path}: no `Route::Predicate` constant")]
		})?;

	let TierExpr = Constant(LandRoot, &Items, &Directory, "Tier")?
		.ok_or_else(|| vec![format!("{Path}: no `Route::Tier` constant")])?;

	let SwallowExpr = Constant(LandRoot, &Items, &Directory, "Swallow")?
		.ok_or_else(|| {
			vec![format!("{Path}: no `Route::Swallow` constant")]
		})?;

	Ok((
		Aliases(&AliasExpr, Path)?,
		Predicates(&PredicateExpr, Path)?,
		Tiers(&TierExpr, Path)?,
		Swallows(&SwallowExpr, Path)?,
	))
}
