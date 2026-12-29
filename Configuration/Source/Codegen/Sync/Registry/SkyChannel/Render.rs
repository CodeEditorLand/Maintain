//! # Codegen::Sync::Registry::SkyChannel::Render: render the Sky channel mirror as TypeScript
//!
//! ## Contract
//!
//! - `Fn(Found:&[Channel::Struct]) -> Type<String>`: render the
//!   `SkyChannels.ts` skeleton through the TypeScript
//!   `Syntactic::TypeScript::Machine`: the `SkyChannels` rows are composed as a
//!   `Model::Value::Enum::Array` wrapped in `AsConst`, the count as a
//!   `Model::Value::Enum::Number`, and both are patched at their OXC spans
//!   (mechanism: one `Machine::Entry::Run::Fn` call). `SkyChannelName` derives
//!   from the rendered rows (`(typeof SkyChannels)[number]["Name"]`) instead of
//!   a second generated union.
//! - `MUST` validate the rendered TypeScript with
//!   `Codegen::Engine::Table::Validate`.
//! - `MUST NOT` write; the caller owns the dry-run and write decision.

/// Render the Sky channel mirror as TypeScript.
pub fn Fn(Found:&[Channel::Struct]) -> Type<String> {
	let Patches:[(String, Value); 2] = [
		(
			"SkyChannels".to_string(),
			Value::AsConst(Box::new(Value::Array({
				let Eliminated:Vec<Value> = Found
					.iter()
					.map(|Each| {
						Value::Object(vec![
							(
								"Name".to_string(),
								Value::String(Each.Name.clone()),
							),
							(
								"EmittedFrom".to_string(),
								Value::Array(
									Each.EmittedFrom
										.iter()
										.map(|Path| Value::String(Path.clone()))
										.collect(),
								),
							),
							(
								"ListenedFromSky".to_string(),
								Value::Bool(Each.ListenedFromSky),
							),
						])
					})
					.collect();

				Eliminated
			}))),
		),
		("SkyChannelCount".to_string(), Value::Number(Found.len() as f64)),
	];

	let Rendered = Run::Fn(super::Constants::Template::Const, &Patches)
		.map_err(|Each| Enum::Manifest(format!("SkyChannels: {Each}")))?;

	crate::Codegen::Engine::Table::Validate::Fn("SkyChannels", &Rendered)
}

use Syntactic::TypeScript::{Machine::Entry::Run, Model::Value::Enum as Value};
use ::Derive::SkyChannel::Project::Channel;
use crate::Runtime::Error::Enum;
use crate::Runtime::Error::Result::Type;
