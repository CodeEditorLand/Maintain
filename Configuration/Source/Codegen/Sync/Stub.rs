//! # Codegen::Sync::Stub: the channel stub mirror from Derive::Stub
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact>`: read the `ChannelStub::Table`
//!   constant through `Derive::Stub::Extract`, render `ChannelStubMap.ts` (rows
//!   plus the sentinel hydrator) and return its path and text.
//! - `MUST` sort the rows by `Channel` so the mirror is independent of
//!   declaration order (mechanism: `sort_by`).
//! - `MUST` derive the rows from the syntax-aware extractor, never from a regex
//!   over the file text (mechanism: the one extract call).
//! - `MUST` accept an empty table: every channel served by a Mountain handler
//!   is the burn-down goal (mechanism: no empty check).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not validate that a row's `Methods` text is a JSON object; the
//!   consumer hydrator owns that.
//! - Does not validate the TypeScript beyond `Codegen::Table::Validate`.
//!
//! Because: the stub table is one authored constant, so the build can render
//! the mirror without a human running a generator.

use std::path::Path;

use crate::{Derive::Stub::Project::Row, Runtime::Error::Result::Type};

/// The single source of truth for the channel stub table.
const Source:&str = "Element/Common/Configuration/Source/IPC/ChannelStub.rs";

/// The generated TypeScript mirror of the channel stub table.
const Destination:&str = "Element/Wind/Source/IPC/ChannelStubMap.ts";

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
	let mut Out = Hosted::Text::Builder::New();

	Out.Line(&Hosted::TS::Comment(&format!(
		"TS mirror of `IPC::ChannelStub::Table` in {Source} (single \
		 source of truth; add entries there, never here)."
	)));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::Export(&Hosted::TS::TypeAlias(
		"StubRow",
		&Hosted::TS::InlineTypeLiteral(&[
			format!("{};", Hosted::TS::Property("Channel", "string")),
			Hosted::TS::Property("Methods", "Record<string, unknown>"),
		]),
	)));

	Out.Line(&Hosted::TS::Blank());

	let mut Sorted:Vec<&Row::Struct> = Rows.iter().collect();

	Sorted.sort_by(|Left, Right| Left.Channel.cmp(&Right.Channel));

	let RowItems:Vec<String> = Sorted
		.iter()
		.map(|Each| {
			Hosted::TS::InlineObject(&[
				Hosted::TS::Property(
					"Channel",
					&Hosted::TS::Quote(&Each.Channel),
				),
				Hosted::TS::Property("Methods", &Each.Methods),
			])
		})
		.collect();

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Const(
		"StubRows",
		Some("ReadonlyArray<StubRow>"),
		&Hosted::TS::Array(&RowItems),
	)));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::DocBlock(&[
		"Turn `{\"__Stub\":\"Undefined\"}` / \
		 `{\"__Stub\":\"Resolved\",\"Value\":...}` back "
			.to_string(),
		"into `undefined` and a settled Promise.".to_string(),
	]));

	let StubCheck = |Value:&str| {
		format!(
			"Obj[{}] === {}",
			Hosted::TS::Quote("__Stub"),
			Hosted::TS::Quote(Value)
		)
	};

	Out.Line(&Hosted::TS::Method(
		"function HydrateValue(Value: unknown): unknown",
		Some(&Hosted::TS::Block(&[
			Hosted::TS::If(
				"Value === null || typeof Value !== \"object\"",
				&Hosted::TS::Return("Value"),
				None,
			),
			Hosted::TS::Blank(),
			Hosted::TS::If(
				"Array.isArray(Value)",
				&Hosted::TS::Return("Value.map(HydrateValue)"),
				None,
			),
			Hosted::TS::Blank(),
			Hosted::TS::Const(
				"Obj",
				Some("Record<string, unknown>"),
				"Value as Record<string, unknown>",
			),
			Hosted::TS::Blank(),
			Hosted::TS::If(
				&StubCheck("Undefined"),
				&Hosted::TS::Return("undefined"),
				None,
			),
			Hosted::TS::Blank(),
			Hosted::TS::If(
				&StubCheck("Resolved"),
				&Hosted::TS::Return(&format!(
					"Promise.resolve(HydrateValue(Obj[{}]))",
					Hosted::TS::Quote("Value")
				)),
				None,
			),
			Hosted::TS::Blank(),
			Hosted::TS::Const("Out", Some("Record<string, unknown>"), "{}"),
			Hosted::TS::Blank(),
			Hosted::TS::ForOf(
				"[Key, Each]",
				"Object.entries(Obj)",
				&Hosted::TS::Assign("Out[Key]", "HydrateValue(Each)"),
			),
			Hosted::TS::Blank(),
			Hosted::TS::Return("Out"),
		])),
	));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::Doc(
		"The hydrated stub table: channel id → method → value.",
	));

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Method(
		"function HydrateStub(\n\tRows: \
	                            ReadonlyArray<StubRow> = StubRows,\n): \
	                            Record<string, Record<string, unknown>>",
		Some(&Hosted::TS::Block(&[
			Hosted::TS::Const(
				"Out",
				Some("Record<string, Record<string, unknown>>"),
				"{}",
			),
			Hosted::TS::Blank(),
			Hosted::TS::ForOf(
				"Row",
				"Rows",
				&Hosted::TS::Block(&[Hosted::TS::Assign(
					"Out[Row.Channel]",
					"HydrateValue(Row.Methods) as Record<string, unknown>",
				)]),
			),
			Hosted::TS::Blank(),
			Hosted::TS::Return("Out"),
		])),
	)));

	let Rendered = Out.Finish();

	super::super::Table::Validate("ChannelStubMap", &Rendered)
}
