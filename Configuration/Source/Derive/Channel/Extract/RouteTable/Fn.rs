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
use crate::Derive::Channel::Extract::RouteTable::Predicates::Fn as Predicates;
use crate::Derive::Channel::Extract::RouteTable::Swallows::Fn as Swallows;
use crate::Derive::Channel::Extract::RouteTable::Tiers::Fn as Tiers;
use crate::Derive::Channel::Project::{Alias, Predicate, Swallow, Tier};

/// The `#[path = "..."]` value of one out-of-line module, when it carries one.
fn PathAttr(Module:&syn::ItemMod) -> Option<String> {
	for Attr in &Module.attrs {
		if !Attr.path().is_ident("path") {
			continue;
		}

		if let syn::Meta::NameValue(Pair) = &Attr.meta {
			if let syn::Expr::Lit(Lit) = &Pair.value {
				if let syn::Lit::Str(Text) = &Lit.lit {
					return Some(Text.value());
				}
			}
		}
	}

	None
}

/// Parse one module file under the Land root, naming the relative path in
/// errors.
fn ParseModule(
	LandRoot:&StdPath,

	Relative:&str,
) -> Result<syn::File, Vec<String>> {
	let At = LandRoot.join(Relative);

	let Text = std::fs::read_to_string(&At)
		.map_err(|Why| vec![format!("{Relative}: {Why}")])?;

	syn::parse_file(&Text).map_err(|Why| vec![format!("{Relative}: {Why}")])
}

/// The initialiser of `Name` inside `Items`, following an out-of-line
/// `#[path]` module's `Const` leaf when the constant lives in its own file.
fn Constant(
	LandRoot:&StdPath,

	Items:&[syn::Item],

	Directory:&StdPath,

	Name:&str,
) -> Result<Option<syn::Expr>, Vec<String>> {
	if let Some(Expr) = Const(Items, Name) {
		return Ok(Some(Expr.clone()));
	}

	let Module = Items.iter().find_map(|Item| {
		match Item {
			syn::Item::Mod(Value) if Value.ident == Name => Some(Value),

			_ => None,
		}
	});

	let Some(Module) = Module else {
		return Ok(None);
	};

	if let Some((_, SubItems)) = &Module.content {
		return Ok(Const(SubItems, "Const").cloned());
	}

	let Relative = PathAttr(Module).unwrap_or_else(|| format!("{Name}.rs"));

	let Relative = Directory.join(&Relative).to_string_lossy().replace('\\', "/");

	let Parsed = ParseModule(LandRoot, &Relative)?;

	Ok(Const(&Parsed.items, "Const").cloned())
}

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
