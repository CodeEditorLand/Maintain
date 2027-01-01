//! # Codegen::Engine::Table::Render: render a TypeScript object table
//!
//! ## Contract
//!
//! - `Fn(Source:&str, Rows:&[(String, String)], Tail:&str) -> Type<String>`:
//!   read the sibling `Table.ts` skeleton, compose the rows as a TypeScript
//!   `Model::Value::Object_Spaced` wrapped in `AsConst`/`Satisfies`, and run
//!   the `Syntactic::TypeScript::Machine` `Read -> Compose -> Validate ->
//!   Render -> Diff` pass over the `export default` declaration named
//!   `default`; the pass is render-only and the shared write stage gates the
//!   emitted `.ts` at its real path.
//! - Refuses an invalid skeleton, collision, rendered value or type tail as
//!   `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not validate row names or values; it renders what it is given.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   the emitted `.ts` once at its real path.
//! - Does not write or compare files; `Codegen::Engine::Emit::Write` owns the
//!   write and byte comparison.
//! - Does not probe the pre-render cache itself; the calling generator probes
//!   `Codegen::Engine::Emit::Skip` with the canonical row/skeleton material
//!   before calling `Fn`, so an unchanged artifact skips this OXC render.

/// Render a TypeScript object table mirroring a Rust registry.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the TypeScript machine refuses the skeleton, a
/// collision, the rendered value or the type tail.
pub fn Fn(
	Source: &str,

	Rows: &[(String, String)],

	Tail: &str,
) -> ErrorResultType<String> {
	use Syntactic::TypeScript::{
		Machine,
		Model::{
			Type::TypeScriptModelEnum as Type_Tail,
			Value::ModelValueEnum as Value,
		},
	};

	Machine::Entry::Render::Fn(
		&super::Constants::Template::Const.replace("__SOURCE__", Source),
		&{
			let Eliminated: [(String, Value); 1] = [(
				"default".to_string(),
				Value::Satisfies(
					Box::new(Value::AsConst(Box::new(Value::Object_Spaced({
						let Eliminated: Vec<(String, Value)> = Rows
							.iter()
							.map(|(Name, Value)| {
								(Name.clone(), Value::String(Value.clone()))
							})
							.collect();

						Eliminated
					})))),
					Type_Tail::Named(Tail.to_string()),
				),
			)];

			Eliminated
		},
	)
	.map_err(|Each| RuntimeErrorEnum::Manifest(format!("Table: {Each}")))
}

use crate::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
