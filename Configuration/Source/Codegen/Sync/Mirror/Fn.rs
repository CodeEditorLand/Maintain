//! # Codegen::Sync::Mirror::Fn: render one macro table as a TS mirror
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <Request>) -> Type<Artefact>`: read the rows, apply the
//!   aliases, render the `default` table through `Codegen::Table::Render`
//!   (TypeScript `Model::Value` through the `Machine`) and validate with
//!   `Codegen::Table::Validate`.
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

use std::path::Path;

use crate::Runtime::Error::Result::Type;

/// Render one macro table as a TypeScript mirror.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed, the table
/// is empty, or the rendered TypeScript does not parse.
pub fn Fn(
	LandRoot:&Path,

	Request:super::Request<'_>,
) -> Type<super::super::Artefact> {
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

	let Table = super::super::super::Table::Render(
		Request.Source,
		&Pairs,
		Request.Tail,
	)?;

	let Rendered = super::super::super::Table::Validate(Request.Tag, &Table)?;

	Ok(super::super::Artefact {
		Path:LandRoot.join(Request.Destination),

		Text:Rendered,
	})
}
