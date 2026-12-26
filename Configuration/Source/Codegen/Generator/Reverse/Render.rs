//! # Codegen::Generator::Reverse::Render: render the generated reverse route manifest
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Route::Struct]) -> Type<String>`: compose the derived rows as
//!   `Syntactic::TypeScript::Model::Value::Enum::Array` of `ReverseRouteRow`
//!   objects and run the TypeScript `Read -> Compose -> Validate -> Render ->
//!   Diff` machine over the authored `Reverse.ts` skeleton, where OXC AST
//!   codegen owns the row layout, replacing `ReverseRoutes` (`as const` typed
//!   rows), `ReverseRowCount`, `ReverseRouteCount`, `ReverseNotificationCount`
//!   and `ReverseRequestCount` from the same row list.
//! - `MUST` count distinct keys (`ReverseRouteCount`), notification rows,
//!   request rows and all rows from the same row list (mechanism: one pass over
//!   `Rows`).
//! - Refuses a skeleton parse, patch collision, missing initialiser or
//!   unparsable rendered TypeScript as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not verify that every route key has sender evidence; `Source` records
//!   `HandTable` when no witness is found.
//! - The TypeScript machine patches existing declaration initialisers; a
//!   skeleton without one of the five declarations or its initialiser is
//!   refused.

/// Render the generated reverse route manifest text.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the skeleton does not parse, a patch collides,
/// a declaration has no initialiser or the rendered TypeScript does not parse.
pub fn Fn(Rows:&[Route]) -> Type<String> {

	let Notification =
		Rows.iter().filter(|Each| Each.Kind == "Notification").count();

	let Request = Rows.iter().filter(|Each| Each.Kind == "Request").count();

	let mut Keys:Vec<&str> =
		Rows.iter().map(|Each| Each.Key.as_str()).collect();

	Keys.sort_unstable();

	Keys.dedup();

	let Patches:[(String, Value); 5] = [
		(
			"ReverseRoutes".to_string(),

			Value::AsConst(Box::new(Value::Array({
				let Eliminated:Vec<Value> = Rows
					.iter()
					.map(|Each| {
						Value::Object(vec![
							(
								"Key".to_string(),

								Value::String(Each.Key.clone()),
							),

							(
								"Kind".to_string(),

								Value::String(Each.Kind.clone()),
							),

							(
								"Shape".to_string(),

								Value::String(Each.Shape.clone()),
							),

							(
								"Proxy".to_string(),

								Value::String(Each.Proxy.clone()),
							),

							(
								"Family".to_string(),

								Value::String(Each.Family.clone()),
							),

							(
								"HandlerId".to_string(),

								Value::String(Each.HandlerID.clone()),
							),

							(
								"Source".to_string(),

								Value::String(Each.Source.clone()),
							),
						])
					})
					.collect();

				Eliminated
			}))),
		),

		("ReverseRowCount".to_string(), Value::Number(Rows.len() as f64)),

		("ReverseRouteCount".to_string(), Value::Number(Keys.len() as f64)),

		(
			"ReverseNotificationCount".to_string(),

			Value::Number(Notification as f64),
		),

		("ReverseRequestCount".to_string(), Value::Number(Request as f64)),
	];

	let Rendered = Syntactic::TypeScript::Machine::Entry::Run::Fn(
		super::Constants::Skeleton::Const,

		&Patches,
	)
	.map_err(Enum::Manifest)?;

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	crate::Codegen::Engine::Table::Validate::Fn("ReverseRoutes", &Rendered)
}

use crate::{
	Derive::Reverse::Project::Route::Struct::Struct as Route,
	Runtime::Error::{Enum, Result::Type},
};
