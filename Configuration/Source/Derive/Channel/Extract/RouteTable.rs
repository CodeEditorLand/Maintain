//! # Derive::Channel::Extract::RouteTable: the channel route metadata read as data
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Path:&str) -> Result<(Vec<Alias::Struct>,
//!   Vec<Predicate::Struct>, Vec<Tier::Struct>, Vec<Swallow::Struct>),
//!   Vec<String>>`: parses the Rust source, finds the `Route` module and
//!   returns the `Alias`, `Predicate`, `Tier` and `Swallow` constants' rows in
//!   declaration order.
//! - `MUST` read the rows from the constants' initialisers, never from a regex
//!   over the file text (mechanism: `syn::parse_file` and
//!   `Derive::Table::Array`).
//! - Refuses a source that does not parse, a missing `Route` module, a missing
//!   `Alias`, `Predicate`, `Tier` or `Swallow` constant, a non-string field and
//!   a row of the wrong arity with `Err(Vec<String>)` prefixed with `Path`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads only `Route::Alias` (two-element string tuples), `Route::Predicate`
//!   (string list), `Route::Tier` (two-element string tuples) and
//!   `Route::Swallow` (three-element string tuples); other constants in the
//!   module are ignored.
//! - Does not evaluate a constant path; a row built from a named constant is
//!   refused rather than guessed.
//!
//! Cohesive mechanism: `Fn`, `Const`, `Aliases`, `Predicates`, `Tiers` and
//! `Swallows` are one extraction pass over the `Route` module.

use super::super::Project::{Alias, Predicate, Swallow, Tier};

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

/// The initialiser of one named constant in the module's items.
fn Const<'a>(Items:&'a [syn::Item], Name:&str) -> Option<&'a syn::Expr> {

	Items.iter().find_map(|Item| {
		match Item {
			syn::Item::Const(Value) if Value.ident == Name => {
				Some(Value.expr.as_ref())
			},

			_ => None,
		}
	})
}

/// Read the `(Channel, Prefix)` rows of the `Alias` constant.
fn Aliases(
	Expression:&syn::Expr,

	Path:&str,
) -> Result<Vec<Alias::Struct>, Vec<String>> {

	let Array = crate::Derive::Table::Array::Fn(Expression, Path)?;

	let mut Out:Vec<Alias::Struct> = Vec::new();

	for Each in &Array.elems {
		let Fields = match Each {
			syn::Expr::Tuple(Value) => &Value.elems,

			_ => {
				return Err(vec![format!("{Path}: alias row is not a tuple")]);
			},
		};

		let mut Texts:Vec<String> = Vec::new();

		for Field in Fields {
			match crate::Derive::Table::Str::Fn(Field) {
				Some(Value) => Texts.push(Value),

				None => {
					return Err(vec![format!(
						"{Path}: alias row has a non-string field"
					)]);
				},
			}
		}

		match Texts.as_slice() {
			[Channel, Prefix] => {
				Out.push(Alias::Struct {
					Channel:Channel.clone(),

					Prefix:Prefix.clone(),
				})
			},

			_ => {
				return Err(vec![format!(
					"{Path}: alias row does not have two fields"
				)]);
			},
		}
	}

	Ok(Out)
}

/// Read the prefix strings of the `Predicate` constant.
fn Predicates(
	Expression:&syn::Expr,

	Path:&str,
) -> Result<Vec<Predicate::Struct>, Vec<String>> {

	let Array = crate::Derive::Table::Array::Fn(Expression, Path)?;

	let mut Out:Vec<Predicate::Struct> = Vec::new();

	for Each in &Array.elems {
		match crate::Derive::Table::Str::Fn(Each) {
			Some(Prefix) => Out.push(Predicate::Struct { Prefix }),

			None => {
				return Err(vec![format!(
					"{Path}: predicate row is not a string"
				)]);
			},
		}
	}

	Ok(Out)
}

/// Read the `(Prefix, Capability)` rows of the `Tier` constant.
fn Tiers(
	Expression:&syn::Expr,

	Path:&str,
) -> Result<Vec<Tier::Struct>, Vec<String>> {

	let Array = crate::Derive::Table::Array::Fn(Expression, Path)?;

	let mut Out:Vec<Tier::Struct> = Vec::new();

	for Each in &Array.elems {
		let Fields = match Each {
			syn::Expr::Tuple(Value) => &Value.elems,

			_ => {
				return Err(vec![format!("{Path}: tier row is not a tuple")]);
			},
		};

		let mut Texts:Vec<String> = Vec::new();

		for Field in Fields {
			match crate::Derive::Table::Str::Fn(Field) {
				Some(Value) => Texts.push(Value),

				None => {
					return Err(vec![format!(
						"{Path}: tier row has a non-string field"
					)]);
				},
			}
		}

		match Texts.as_slice() {
			[Prefix, Capability] => {
				Out.push(Tier::Struct {
					Prefix:Prefix.clone(),

					Capability:Capability.clone(),
				})
			},

			_ => {
				return Err(vec![format!(
					"{Path}: tier row does not have two fields"
				)]);
			},
		}
	}

	Ok(Out)
}

/// Read the `(Channel, Kind, Owner)` rows of the `Swallow` constant.
fn Swallows(
	Expression:&syn::Expr,

	Path:&str,
) -> Result<Vec<Swallow::Struct>, Vec<String>> {

	let Array = crate::Derive::Table::Array::Fn(Expression, Path)?;

	let mut Out:Vec<Swallow::Struct> = Vec::new();

	for Each in &Array.elems {
		let Fields = match Each {
			syn::Expr::Tuple(Value) => &Value.elems,

			_ => {
				return Err(vec![format!(
					"{Path}: swallow row is not a tuple"
				)]);
			},
		};

		let mut Texts:Vec<String> = Vec::new();

		for Field in Fields {
			match crate::Derive::Table::Str::Fn(Field) {
				Some(Value) => Texts.push(Value),

				None => {
					return Err(vec![format!(
						"{Path}: swallow row has a non-string field"
					)]);
				},
			}
		}

		match Texts.as_slice() {
			[Channel, Kind, Owner] => {
				Out.push(Swallow::Struct {
					Channel:Channel.clone(),

					Kind:Kind.clone(),

					Owner:Owner.clone(),
				})
			},

			_ => {
				return Err(vec![format!(
					"{Path}: swallow row does not have three fields"
				)]);
			},
		}
	}

	Ok(Out)
}
