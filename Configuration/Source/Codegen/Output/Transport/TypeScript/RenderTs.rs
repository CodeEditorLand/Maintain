//! # Codegen::Output::Transport::TypeScript::RenderTs: render the generated TypeScript manifest module
//!
//! ## Contract
//!
//! - `Fn(Model:&Project::Model) -> Type<String>`: compose the TypeScript
//!   manifest `Element/Wind/Source/Transport/Generated/Manifest.ts` as typed
//!   `Syntactic::TypeScript::Model::Value::Enum` objects/arrays and patch the
//!   authored `Transport.ts` skeleton's `ENTRY_COUNT`, `CHANNEL_COUNT`,
//!   `CLASSIFIED_COUNT`, `CHANNELS`, `CLASSIFIED` and the typed
//!   `ENTRIES_0..ENTRIES_7` chunk declarations through
//!   `Syntactic::TypeScript::Machine::Entry::Run::Fn` (OXC AST build,
//!   `oxc_codegen` render, round-trip and type-check gate), then validate the
//!   result through `Codegen::Engine::Table::Validate`. The skeleton owns the
//!   typed chunk declarations and the `ENTRIES` declaration that spreads them,
//!   so every chunk is replaced in place with its type annotation intact and no
//!   untyped declaration is appended.
//! - `MUST NOT` print or splice TypeScript by hand: every generated value is a
//!   typed `Model::Value` rendered by the TypeScript machine (mechanism:
//!   `Machine::Run`).
//! - Refuses a render or validation failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not write or compare the file; `Run::Fn` owns the write decision.

/// Render the generated TypeScript manifest module through the TypeScript
/// machine.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the skeleton does not parse, a patch
/// collides, a declaration has no initialiser, the rendered TypeScript does
/// not round-trip or the type-check gate refuses it.
pub fn Fn(Model:&Project::Model::Struct) -> Type<String> {

	let Channels:Vec<Value> =
		Model.Channels.iter().map(super::Row::Channel::Fn).collect();

	let Classified:Vec<Value> =
		Model.Classified.iter().map(super::Row::Classified::Fn).collect();

	const CHUNK_COUNT:usize = 8;

	let ChunkSize = Model.Entries.len().div_ceil(CHUNK_COUNT).max(1);

	let mut Patches:Vec<(String, Value)> = vec![
		(
			String::from("ENTRY_COUNT"),

			Value::Number(Model.Entries.len() as f64),
		),

		(
			String::from("CHANNEL_COUNT"),

			Value::Number(Model.Channels.len() as f64),
		),

		(
			String::from("CLASSIFIED_COUNT"),

			Value::Number(Model.Classified.len() as f64),
		),

		(String::from("CHANNELS"), Value::Array(Channels)),

		(String::from("CLASSIFIED"), Value::Array(Classified)),
	];

	for Index in 0..CHUNK_COUNT {
		let Rows:Vec<Value> = Model
			.Entries
			.iter()
			.skip(Index * ChunkSize)
			.take(ChunkSize)
			.map(super::Row::Entry::Fn)
			.collect();

		Patches.push((format!("ENTRIES_{Index}"), Value::Array(Rows)));
	}

	let Rendered = Syntactic::TypeScript::Machine::Entry::Run::Fn(
		super::super::Constants::Template::Const,

		&Patches,
	)
	.map_err(Enum::Manifest)?;

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	crate::Codegen::Engine::Table::Validate::Fn("TransportManifest", &Rendered)
}

use crate::{
	Derive::Transport::Project,
	Runtime::Error::{Enum, Result::Type},
};
