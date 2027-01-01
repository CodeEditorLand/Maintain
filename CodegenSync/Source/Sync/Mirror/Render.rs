//! # CodegenSync::Sync::Mirror::Render: render sorted table pairs through the shared TypeScript table template
//!
//! ## Contract
//!
//! - `Fn(Source:&str, Pairs:&[(String, String)], Tail:&str, Tag:&str) ->
//!   Type<String>`: render `Pairs` through
//!   `Generator::Codegen::Engine::Table::Render::Fn` and wrap a refusal as
//!   `Enum::Manifest("<Tag>: ...")`.
//! - `MUST` keep `Table::Render::Fn` as the one table renderer (mechanism: the
//!   one call).
//! - `MUST NOT` write; the caller owns the dry-run and write decision.
//!
//! ## Limits
//!
//! - Does not validate row names or values; `Table::Render` renders what it is
//!   given.

/// Render sorted pairs through the shared TypeScript table template.
///
/// # Errors
///
/// Returns `Enum::Manifest` naming `Tag` when the rendered TypeScript does not
/// parse.
pub fn Fn(
	Source: &str,

	Pairs: &[(String, String)],

	Tail: &str,

	Tag: &str,
) -> ErrorResultType<String> {
	::Generator::Codegen::Engine::Table::Render::Fn(Source, Pairs, Tail)
		.map_err(|Each| {
			match Each {
				RuntimeErrorEnum::Manifest(Cause) => {
					RuntimeErrorEnum::Manifest(format!("{Tag}: {Cause}"))
				},

				Other => RuntimeErrorEnum::Manifest(format!("{Tag}: {Other}")),
			}
		})
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
