//! # Codegen::Sync::Mirror::Fn: render one macro table as a TS mirror
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, Request::Struct) -> Type<Artefact::Struct>`: read the
//!   rows, apply the aliases, render the `default` table through
//!   `Generator::Codegen::Engine::Table::Render` (TypeScript `Model::Value::Enum` through
//!   the `Machine`) and validate with `Generator::Codegen::Engine::Table::Validate`.
//! - `MUST` sort the pairs by wire name, then variant, so the mirror is
//!   independent of declaration order (mechanism: `sort_by`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//! - Refuses an unreadable source, an empty table or a rendered TypeScript that
//!   does not parse as `Enum::Manifest` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not verify the Common `*TablesAgree` test's alias list; the test
//!   remains the cross-check.

/// Render one macro table as a TypeScript mirror.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed, the table
/// is empty, or the rendered TypeScript does not parse.
pub fn Fn(
	LandRoot:&Path,

	Request:super::Request::Struct<'_>,
) -> Type<super::super::Artefact::Struct> {
	let Events =
		super::Rows::Fn(LandRoot, Request.Source, Request.Macro, Request.Kind)?;

	let mut Pairs:Vec<(String, String)> = Events
		.iter()
		.map(|Each| {
			(super::Name::Fn(&Each.Variant, Request.Aliases), Each.Wire.clone())
		})
		.collect();

	Pairs.sort_by(|Left, Right| {
		Left.1.cmp(&Right.1).then_with(|| Left.0.cmp(&Right.0))
	});

	let Table = ::Generator::Codegen::Engine::Table::Render::Fn(
		Request.Source,
		&Pairs,
		Request.Tail,
	)
	.map_err(|Each| {
		match Each {
			Enum::Manifest(Cause) => {
				Enum::Manifest(format!("{}: {Cause}", Request.Tag))
			},

			Other => Enum::Manifest(format!("{}: {Other}", Request.Tag)),
		}
	})?;

	let Rendered =
		::Generator::Codegen::Engine::Table::Validate::Fn(Request.Tag, &Table)?;

	Ok(super::super::Artefact::Struct {
		Path:LandRoot.join(Request.Destination),

		Text:Rendered,
	})
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
