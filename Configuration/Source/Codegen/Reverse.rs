//! # Codegen::Reverse: the generated reverse route manifest and fact section
//!
//! ## Contract
//!
//! - `Render(Rows:&[Route::Struct]) -> Type<String>`: render the sibling
//!   `Reverse.ts` template through `Compile::Template!`, substituting
//!   `__ROWS__` (tab-indented JSON rows as `as const`), `__COUNT__` (distinct
//!   keys), `__NOTIFICATIONS__` (notification rows), `__REQUESTS__` (request
//!   rows) and `__ROW_COUNT__` (all table-entry rows).
//! - `RenderPolicy(Rows:&[Route::Struct], Current:&str) -> Type<String>`:
//!   compose the derived rows as a `Syntactic::TypeScript::Model::Value::Array`
//!   of `RouteFacts` objects and run the TSrc `Read -> Compose -> Validate ->
//!   Render -> Diff` machine over the current `ReversePolicy.ts` text. OXC
//!   parses the module, constructs the `RouteFacts` initialiser AST, renders it
//!   through `oxc_codegen`, round-trips it and replaces only that initialiser
//!   span, leaving the authored policy sections unchanged.
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the rows through
//!   `Derive::Reverse::Fn`, render both outputs, validate the TypeScript
//!   through `Codegen::Table::Validate`, and write
//!   `Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts` and the
//!   `RouteFacts` section of
//!   `Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts` only when
//!   their bytes differ and `DryRun` is false.
//! - `MUST` derive the facts, never read the committed `RouteFacts` as input
//!   (mechanism: `Derive::Reverse::Fn` ignores the generated section).
//! - `MUST` count distinct keys (`ReverseRouteCount`), notification rows,
//!   request rows and all rows from the same row list (mechanism: one pass
//!   over `Rows`).
//! - `MUST NOT` write in a dry run (mechanism: `if DryRun` early return).
//! - Refuses a derivation, rendering, validation or write failure as
//!   `Enum::Manifest` / `Enum::IO`.
//!
//! ## Limits
//!
//! - Does not switch the runtime dispatcher to the generated rows; Phase 1a
//!   keeps `Protocol/Reverse.ts` authoritative for handler behaviour and the
//!   parity test proves the derived metadata still equals it.
//! - Does not verify that every route key has sender evidence; `Source`
//!   records `HandTable` when no witness is found.
//! - The TSrc machine patches an existing `RouteFacts` declaration initialiser;
//!   a policy file without that declaration or its initialiser is refused.
//! - Does not check the result of `create_dir_all`; the generated directory
//!   already exists in the tree.
//!
//! Because: the manifest and the fact section are pure projections of
//! `Derive::Reverse`, so the build and `Codegen --Check` compare the same
//! bytes.

use std::path::Path;

use crate::Derive::Reverse::Project::Route;
use crate::Runtime::Error::{Enum, Result::Type};

/// The provenance producer stamped on the generated manifest.
const Producer:&str = "Maintain Codegen Reverse";

/// The generated reverse route manifest.
const Target:&str =
	"Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts";

/// The authored policy table with the generated `RouteFacts` section.
const PolicyTarget:&str =
	"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts";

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

/// Render the `RouteFacts` section through the TSrc source machine.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the policy text does not parse, does not
/// carry a `RouteFacts` declaration with an initialiser, or the rendered
/// section does not round-trip.
pub fn RenderPolicy(Rows:&[Route::Struct], Current:&str) -> Type<String> {
	use Syntactic::TypeScript::Model::Value;

	let Facts:Vec<Value> = Rows
		.iter()
		.map(|Each| {
			Value::Object(vec![
				("Key".to_string(), Value::String(Each.Key.clone())),

				("Kind".to_string(), Value::String(Each.Kind.clone())),

				("Shape".to_string(), Value::String(Each.Shape.clone())),

				("Proxy".to_string(), Value::String(Each.Proxy.clone())),
			])
		})
		.collect();

	let Patches:[(String, Value); 1] =
		[("RouteFacts".to_string(), Value::Array(Facts))];

	Syntactic::TypeScript::Machine::Run(Current, &Patches)
		.map_err(Enum::Manifest)
}

/// Emit the generated reverse route manifest and fact section.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the rows cannot be derived, rendered or
/// validated, and `Enum::IO` when the target cannot be read or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Rows = crate::Derive::Reverse::Fn(LandRoot)?;

	let Text = Render(&Rows)?;

	let TargetPath = LandRoot.join(Target);

	let RouteChanged =
		super::Table::Differs(&TargetPath, Text.as_bytes(), Producer)?;

	let PolicyPath = LandRoot.join(PolicyTarget);

	let Current = std::fs::read_to_string(&PolicyPath).map_err(|Why| {
		Enum::Manifest(format!(
			"reverse: cannot read `{}`: {Why}",
			PolicyPath.display()
		))
	})?;

	let PolicyText = RenderPolicy(&Rows, &Current)?;

	let PolicyText = super::Table::Validate("ReversePolicy", &PolicyText)?;

	let PolicyChanged = PolicyText != Current;

	if DryRun {
		return Ok(RouteChanged || PolicyChanged);
	}

	if RouteChanged {
		super::Table::Write(&TargetPath, &Text, Producer)?;
	}

	if PolicyChanged {
		std::fs::write(&PolicyPath, &PolicyText).map_err(Enum::IO)?;
	}

	Ok(RouteChanged || PolicyChanged)
}
