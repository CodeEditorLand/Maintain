//! # Codegen::Sync::Registry::Stub::Render: render the channel stub mirror as TypeScript
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Row::Struct]) -> Type<String>`: sort the rows by `Channel` so
//!   the mirror is independent of declaration order (mechanism: `sort_by`).
//! - `MUST` render through the sibling `ChannelStubMap.ts` skeleton and the
//!   `Syntactic::TypeScript::Machine`: the `StubRows` rows are composed as a
//!   `Model::Value::Enum::Array` of objects and patched at its OXC span
//!   (mechanism: one `Machine::Entry::Run::Fn` call).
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
		.replace("__SOURCE__", super::Constants::Source::Const);

	let Rendered = Run::Fn(&Skeleton, &Patches)
		.map_err(|Each| Enum::Manifest(format!("ChannelStubMap: {Each}")))?;

	::Generator::Codegen::Engine::Table::Validate::Fn("ChannelStubMap", &Rendered)
}

use Syntactic::TypeScript::{Machine::Entry::Run, Model::Value::Enum as Value};
use ::Derive::Stub::Project::Row;
use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
