//! # CodegenSync::Sync::Vocabulary::Define::Render: render the build-time define mirror as TypeScript
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Row::ChannelEventRowRow]) -> Type<String>`: sort the rows by
//!   `Define` so the mirror is independent of declaration order (mechanism:
//!   `sort_by`).
//! - `MUST` render through the sibling `Defines.ts` skeleton and the TypeScript
//!   `Syntactic::TypeScript::Machine`: the `DefineTable` rows are composed as a
//!   `Model::Value::Enum::Array` of objects and patched at its OXC span
//!   (mechanism: one `Machine::Entry::Render::Fn` call); the shared write stage
//!   gates the emitted `.ts` once at its real path.
//! - `MUST NOT` write; the caller owns the dry-run and write decision.

/// Render the build-time define mirror (table + resolver) as TypeScript.
pub fn Fn(Rows: &[Row::ProjectRowRow]) -> ErrorResultType<String> {
	let mut Sorted: Vec<&Row::ProjectRowRow> = Rows.iter().collect();

	Sorted.sort_by(|Left, Right| Left.Define.cmp(&Right.Define));

	let Patches: [(String, Value); 1] = [(
		"DefineTable".to_string(),
		Value::Array_Inline({
			let Eliminated: Vec<Value> = Sorted
				.iter()
				.map(|Each| {
					Value::InlineObject(vec![
						(
							"Define".to_string(),
							Value::String(Each.Define.clone()),
						),
						("Env".to_string(), Value::String(Each.Env.clone())),
						(
							"Default".to_string(),
							Value::String(Each.Default.clone()),
						),
						("Kind".to_string(), Value::String(Each.Kind.clone())),
					])
				})
				.collect();

			Eliminated
		}),
	)];

	let Skeleton = Hosted::Text::ReplaceCaseInsensitive::Fn(
		super::Constants::Template::Const,
		"__SOURCE__",
		::DeriveChannel::SkyEvent::Constants::Source::Const,
	);

	let Rendered = Render::Fn(&Skeleton, &Patches).map_err(|Each| {
		RuntimeErrorEnum::Manifest(format!("Defines: {Each}"))
	})?;

	Ok(Rendered)
}

use Syntactic::TypeScript::{
	Machine::Entry::Render,
	Model::Value::ModelValueEnum as Value,
};
use ::Derive::Define::Project::Row;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
