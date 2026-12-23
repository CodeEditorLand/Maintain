//! # Codegen::Sync::Stub: the channel stub mirror from Derive::Stub
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact>`: read the `ChannelStub::Table`
//!   constant through `Derive::Stub::Extract`, render `ChannelStubMap.ts` (rows
//!   plus the sentinel hydrator) and return its path and text.
//! - `MUST` sort the rows by `Channel` so the mirror is independent of
//!   declaration order (mechanism: `sort_by`).
//! - `MUST` render through the sibling `ChannelStubMap.ts` skeleton and the
//!   `Syntactic::TypeScript::Machine`: the `StubRows` rows are composed as a
//!   `Model::Value::Array` of objects and patched at its OXC span (mechanism:
//!   one `Machine::Run` call).
//! - `MUST` derive the rows from the syntax-aware extractor, never from a regex
//!   over the file text (mechanism: the one extract call).
//! - `MUST` accept an empty table: every channel served by a Mountain handler
//!   is the burn-down goal (mechanism: no empty check).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not validate that a row's `Methods` text is a JSON object; it is
//!   carried as a TypeScript `Value::Raw` expression and the consumer hydrator
//!   owns the sentinel semantics.
//! - Does not validate the TypeScript beyond `Codegen::Table::Validate`.
//!
//! Because: the stub table is one authored constant, so the build can render
//! the mirror without a human running a generator.

use std::path::Path;

use Syntactic::TypeScript::{Machine, Model::Value};

use crate::{
	Derive::Stub::Project::Row,
	Runtime::Error::{Enum, Result::Type},
};

/// The single source of truth for the channel stub table.
const Source:&str = "Element/Common/Configuration/Source/IPC/ChannelStub.rs";

/// The generated TypeScript mirror of the channel stub table.
const Destination:&str = "Element/Wind/Source/IPC/ChannelStubMap.ts";

/// Tracks the TypeScript template so cargo rebuilds when it changes.
const _Template_Source:&str = include_str!("ChannelStubMap.ts");

/// Compiled `ChannelStubMap.ts` template (Rest, build time).
const Template:&str =
	Compile::Template!("Configuration/Source/Codegen/Sync/ChannelStubMap.ts");

/// Render the channel stub mirror (rows + sentinel-hydrating loader).
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed, or when
/// the rendered TypeScript does not parse.
pub fn Fn(LandRoot:&Path) -> Type<super::Artefact> {
	let At = LandRoot.join(Source);

	let Text = super::Read::Fn(&At)?;

	let Rows =
		crate::Derive::Stub::Extract::Fn(&Text, Source).map_err(|Each| {
			crate::Runtime::Error::Enum::Manifest(Each.join("; "))
		})?;

	Ok(super::Artefact { Path:LandRoot.join(Destination), Text:Render(&Rows)? })
}

/// Render the channel stub mirror (rows + sentinel-hydrating loader).
fn Render(Rows:&[Row::Struct]) -> Type<String> {
	let mut Sorted:Vec<&Row::Struct> = Rows.iter().collect();

	Sorted.sort_by(|Left, Right| Left.Channel.cmp(&Right.Channel));

	let RowItems:Vec<Value> = Sorted
		.iter()
		.map(|Each| {
			Value::InlineObject(vec![
				("Channel".to_string(), Value::String(Each.Channel.clone())),
				("Methods".to_string(), Value::Raw(Each.Methods.clone())),
			])
		})
		.collect();

	let Patches:[(String, Value); 1] =
		[("StubRows".to_string(), Value::Array_Inline(RowItems))];

	let Skeleton = Template.replace("__SOURCE__", Source);

	let Rendered = Machine::Run(&Skeleton, &Patches)
		.map_err(|Each| Enum::Manifest(format!("ChannelStubMap: {Each}")))?;

	super::super::Table::Validate("ChannelStubMap", &Rendered)
}
