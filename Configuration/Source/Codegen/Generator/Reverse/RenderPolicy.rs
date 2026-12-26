//! # Codegen::Generator::Reverse::RenderPolicy: render the `RouteFacts` section
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Route::Struct], Current:&str) -> Type<String>`: compose the
//!   derived rows as a `Syntactic::TypeScript::Model::Value::Enum::Array` of
//!   `RouteFacts` objects and run the TypeScript `Read -> Compose -> Validate
//!   -> Render -> Diff` machine over the current `ReversePolicy.ts` text. OXC
//!   parses the module, constructs the `RouteFacts` initialiser AST, renders it
//!   through `oxc_codegen`, round-trips it and replaces only that initialiser
//!   span, leaving the authored policy sections unchanged.
//! - Refuses a policy text that does not parse, does not carry a `RouteFacts`
//!   declaration with an initialiser, or whose rendered section does not
//!   round-trip.
//!
//! ## Limits
//!
//! - Replaces only the `RouteFacts` initialiser; the authored sections are left
//!   untouched.

/// Render the `RouteFacts` section through the TypeScript source machine.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the policy text does not parse, does not
/// carry a `RouteFacts` declaration with an initialiser, or the rendered
/// section does not round-trip.
pub fn Fn(Rows:&[Route], Current:&str) -> Type<String> {

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	Syntactic::TypeScript::Machine::Entry::Run::Fn(Current, &{
		let Eliminated:[(String, Value); 1] = [(
			"RouteFacts".to_string(),

			Value::Array({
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
						])
					})
					.collect();

				Eliminated
			}),
		)];

		Eliminated
	})
	.map_err(Enum::Manifest)
}

use crate::{
	Derive::Reverse::Project::Route::Struct::Struct as Route,
	Runtime::Error::{Enum, Result::Type},
};
