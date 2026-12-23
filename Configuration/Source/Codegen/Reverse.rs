//! # Codegen::Reverse: the generated reverse route manifest and fact section
//!
//! ## Contract
//!
//! - `Render(Rows:&[Route::Struct]) -> Type<String>`: compose the derived rows
//!   as `Syntactic::TypeScript::Model::Value::Array` of `ReverseRouteRow`
//!   objects and run the TypeScript `Read -> Compose -> Validate -> Render ->
//!   Diff` machine over the authored `Reverse.ts` skeleton, where OXC AST
//!   codegen owns the row layout, replacing `ReverseRoutes` (`as const` typed
//!   rows), `ReverseRowCount`, `ReverseRouteCount`, `ReverseNotificationCount`
//!   and `ReverseRequestCount` from the same row list.
//! - `RenderPolicy(Rows:&[Route::Struct], Current:&str) -> Type<String>`:
//!   compose the derived rows as a `Syntactic::TypeScript::Model::Value::Array`
//!   of `RouteFacts` objects and run the TypeScript `Read -> Compose ->
//!   Validate -> Render -> Diff` machine over the current `ReversePolicy.ts`
//!   text. OXC parses the module, constructs the `RouteFacts` initialiser AST,
//!   renders it through `oxc_codegen`, round-trips it and replaces only that
//!   initialiser span, leaving the authored policy sections unchanged.
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the rows through
//!   `Derive::Reverse::Fn`, render both outputs, validate the TypeScript
//!   through `Codegen::Table::Validate`, write
//!   `Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts` through
//!   `Codegen::Emit::Write`, and write the `RouteFacts` section of
//!   `Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts` only when
//!   their bytes differ and `DryRun` is false.
//! - `MUST` derive the facts, never read the committed `RouteFacts` as input
//!   (mechanism: `Derive::Reverse::Fn` ignores the generated section).
//! - `MUST` count distinct keys (`ReverseRouteCount`), notification rows,
//!   request rows and all rows from the same row list (mechanism: one pass over
//!   `Rows`).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and the policy write follows the `if DryRun` early return).
//! - Refuses a derivation, rendering, validation or write failure as
//!   `Enum::Manifest` / `Enum::IO`.
//!
//! ## Limits
//!
//! - Does not switch the runtime dispatcher to the generated rows; Phase 1a
//!   keeps `Protocol/Reverse.ts` authoritative for handler behaviour and the
//!   parity test proves the derived metadata still equals it.
//! - Does not verify that every route key has sender evidence; `Source` records
//!   `HandTable` when no witness is found.
//! - The TypeScript machine patches existing declaration initialisers; a
//!   skeleton without one of the five declarations or its initialiser is
//!   refused.
//! - Does not check the result of `create_dir_all`; the generated directory
//!   already exists in the tree.
//! - `ReversePolicy.ts` is authored except for the generated `RouteFacts`
//!   section, so that one section is compared and written directly; the
//!   shared write stage would stamp a second provenance banner and reformat
//!   the authored sections.
//!
//! Because: the manifest and the fact section are pure projections of
//! `Derive::Reverse`, so the build and `Codegen --Check` compare the same
//! bytes.

use std::path::Path;

use crate::{
	Derive::Reverse::Project::Route,
	Runtime::Error::{Enum, Result::Type},
};

/// The provenance producer stamped on the generated manifest.
const Producer:&str = "Maintain Codegen Reverse";

/// The generated reverse route manifest.
const Target:&str = "Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts";

/// The authored policy table with the generated `RouteFacts` section.
const PolicyTarget:&str =
	"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts";

/// The authored `Reverse.ts` skeleton the TypeScript machine patches;
/// `include_str!` tracks it so cargo rebuilds when it changes.
const Skeleton:&str = include_str!("Reverse.ts");

/// Render the generated reverse route manifest text.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the skeleton does not parse, a patch collides,
/// a declaration has no initialiser or the rendered TypeScript does not parse.
pub fn Render(Rows:&[Route::Struct]) -> Type<String> {
	use Syntactic::TypeScript::Model::Value;

	let Notification =
		Rows.iter().filter(|Each| Each.Kind == "Notification").count();

	let Request = Rows.iter().filter(|Each| Each.Kind == "Request").count();

	let mut Keys:Vec<&str> =
		Rows.iter().map(|Each| Each.Key.as_str()).collect();

	Keys.sort_unstable();

	Keys.dedup();

	let Facts:Vec<Value> = Rows
		.iter()
		.map(|Each| {
			Value::Object(vec![
				("Key".to_string(), Value::String(Each.Key.clone())),
				("Kind".to_string(), Value::String(Each.Kind.clone())),
				("Shape".to_string(), Value::String(Each.Shape.clone())),
				("Proxy".to_string(), Value::String(Each.Proxy.clone())),
				("Family".to_string(), Value::String(Each.Family.clone())),
				(
					"HandlerId".to_string(),
					Value::String(Each.HandlerId.clone()),
				),
				("Source".to_string(), Value::String(Each.Source.clone())),
			])
		})
		.collect();

	let Patches:[(String, Value); 5] = [
		(
			"ReverseRoutes".to_string(),
			Value::AsConst(Box::new(Value::Array(Facts))),
		),
		("ReverseRowCount".to_string(), Value::Number(Rows.len() as f64)),
		("ReverseRouteCount".to_string(), Value::Number(Keys.len() as f64)),
		(
			"ReverseNotificationCount".to_string(),
			Value::Number(Notification as f64),
		),
		("ReverseRequestCount".to_string(), Value::Number(Request as f64)),
	];

	let Rendered = Syntactic::TypeScript::Machine::Run(Skeleton, &Patches)
		.map_err(Enum::Manifest)?;

	super::Table::Validate("ReverseRoutes", &Rendered)
}

/// Render the `RouteFacts` section through the TypeScript source machine.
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
/// validated, or the route cannot be written, and `Enum::IO` when the authored
/// policy cannot be written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Rows = crate::Derive::Reverse::Fn(LandRoot)?;

	let Text = Render(&Rows)?;

	let TargetPath = LandRoot.join(Target);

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

	let RouteEmit =
		super::Emit::Write(&TargetPath, &Text, Producer, DryRun, None)?;

	let RouteChanged = RouteEmit.Changed;

	if DryRun {
		return Ok(RouteChanged || PolicyChanged);
	}

	if PolicyChanged {
		std::fs::write(&PolicyPath, &PolicyText).map_err(Enum::IO)?;
	}

	Ok(RouteChanged || PolicyChanged)
}
