//! # CodegenSync::Sync::Registry::Stub::Render: render the channel stub mirror as TypeScript
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Row::Struct]) -> Type<String>`: sort the rows by `Channel` so
//!   the mirror is independent of declaration order (mechanism: `sort_by`).
//! - `MUST` render through the sibling `ChannelStubMap.ts` skeleton and the
//!   `Syntactic::TypeScript::Machine`: the `StubRows` rows are composed as a
//!   `Model::Value::Enum::Array` of objects and patched at its OXC span
//!   (mechanism: one `Machine::Entry::Render::Fn` call); the shared write stage
//!   gates the emitted `.ts` once at its real path.
//! - `MUST NOT` write; the caller owns the dry-run and write decision.

/// Render the channel stub mirror (rows + sentinel-hydrating loader).
pub fn Fn(Rows:&[Row::Struct]) -> Type<String> {
	let mut Sorted:Vec<&Row::Struct> = Rows.iter().collect();

	Sorted.sort_by(|Left, Right| Left.Channel.cmp(&Right.Channel));

	let Patches:[(String, Value); 1] = [(
		"StubRows".to_string(),
		Value::Array_Inline({
			let Eliminated:Vec<Value> = Sorted
				.iter()
				.map(|Each| {
					Value::InlineObject(vec![
						(
							"Channel".to_string(),
							Value::String(Each.Channel.clone()),
						),
						(
							"Methods".to_string(),
							Value::Raw(Each.Methods.clone()),
						),
					])
				})
				.collect();

			Eliminated
		}),
	)];

	let Skeleton = super::Constants::Template::Const
		.replace("__SOURCE__", ::DeriveChannel::SkyEvent::Constants::Source::Const);

	let Rendered = Render::Fn(&Skeleton, &Patches)
		.map_err(|Each| Enum::Manifest(format!("ChannelStubMap: {Each}")))?;

	Ok(Rendered)
}

use Syntactic::TypeScript::{
	Machine::Entry::Render,
	Model::Value::Enum as Value,
};
use ::DeriveChannel::Stub::Project::Row;
use ::Generator::Runtime::Error::{Enum, Result::Type};
