//! # Codegen::Reverse: the generated reverse route manifest
//!
//! ## Contract
//!
//! - `Render(Rows:&[Route::Struct]) -> Type<String>`: render the sibling
//!   `Reverse.ts` template through `Compile::Template!`, substituting
//!   `__ROWS__` (tab-indented JSON rows as `as const`), `__COUNT__` (distinct
//!   keys), `__NOTIFICATIONS__` (notification rows), `__REQUESTS__` (request
//!   rows) and `__ROW_COUNT__` (all table-entry rows).
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the rows through
//!   `Derive::Reverse::Fn`, render, validate the TypeScript through
//!   `Codegen::Table::Validate`, and write
//!   `Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts` only when its
//!   bytes differ and `DryRun` is false.
//! - `MUST` count distinct keys (`ReverseRouteCount`), notification rows,
//!   request rows and all rows from the same row list (mechanism: one pass
//!   over `Rows`).
//! - `MUST NOT` write in a dry run (mechanism: `if DryRun` early return).
//! - Refuses a derivation, rendering, validation or write failure as
//!   `Enum::Manifest` / `Enum::IO`.
//!
//! ## Limits
//!
//! - Does not switch the runtime dispatcher to the generated rows; Phase 0
//!   keeps `Protocol/Reverse.ts` authoritative.
//! - Does not verify that every route key has sender evidence; `Source`
//!   records `HandTable` when no witness is found.
//! - Does not check the result of `create_dir_all`; the generated directory
//!   already exists in the tree.
//!
//! Because: the manifest is a pure projection of `Derive::Reverse`, so the
//! build and `Codegen --Check` compare the same bytes.

use std::path::Path;

use crate::Derive::Reverse::Project::Route;
use crate::Runtime::Error::{Enum, Result::Type};

/// The provenance producer stamped on the generated manifest.
const Producer:&str = "Maintain Codegen Reverse";

/// The generated reverse route manifest.
const Target:&str =
	"Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts";

/// Tracks the TypeScript template so cargo rebuilds when it changes.
const _Template_Source:&str = include_str!("Reverse.ts");

/// Compiled `Reverse.ts` template (Rest, build time).
const Template:&str = Compile::Template!("Configuration/Source/Codegen/Reverse.ts");

/// Render the generated reverse route manifest text.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the rows cannot be serialised or the rendered
/// TypeScript does not parse.
pub fn Render(Rows:&[Route::Struct]) -> Type<String> {
	let Notification = Rows
		.iter()
		.filter(|Each| Each.Kind == "Notification")
		.count();

	let Request = Rows.iter().filter(|Each| Each.Kind == "Request").count();

	let mut Keys:Vec<&str> = Rows.iter().map(|Each| Each.Key.as_str()).collect();

	Keys.sort_unstable();

	Keys.dedup();

	let Text =
		Tabular::JSON::Tabbed(Rows).map_err(|Cause| Enum::Manifest(Cause))?;

	let Rows_Text = Hosted::TS::As::Fn(&Text, "const");

	let Rendered = Hosted::Template::Apply::Fn(
		Template,

		&[
			("__ROWS__", &Rows_Text),
			("__COUNT__", &Hosted::TS::Number::Fn(Keys.len())),
			("__NOTIFICATIONS__", &Hosted::TS::Number::Fn(Notification)),
			("__REQUESTS__", &Hosted::TS::Number::Fn(Request)),
			("__ROW_COUNT__", &Hosted::TS::Number::Fn(Rows.len())),
		],
	);

	super::Table::Validate("ReverseRoutes", &Rendered)
}

/// Emit the generated reverse route manifest.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the rows cannot be derived, rendered or
/// validated, and `Enum::IO` when the target cannot be read or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Rows = crate::Derive::Reverse::Fn(LandRoot)?;

	let Text = Render(&Rows)?;

	let TargetPath = LandRoot.join(Target);

	match super::Table::Differs(&TargetPath, Text.as_bytes(), Producer)? {
		false => return Ok(false),

		true => {},
	}

	if DryRun {
		return Ok(true);
	}

	super::Table::Write(&TargetPath, &Text, Producer)?;

	Ok(true)
}
