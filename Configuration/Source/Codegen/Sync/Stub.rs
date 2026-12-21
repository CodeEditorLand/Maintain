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

	let StubCheck = |Value:&str| {
		Hosted::TS::Binary(
			&Hosted::TS::Index("Obj", &Hosted::TS::Quote("__Stub")),
			"===",
			&Hosted::TS::Quote(Value),
		)
	};

	let RecordType = Hosted::TS::Generic(
		"Record",
		&["string".to_string(), "unknown".to_string()],
	);

	let NestedRecord = Hosted::TS::Generic(
		"Record",
		&[
			"string".to_string(),
			Hosted::TS::Generic(
				"Record",
				&["string".to_string(), "unknown".to_string()],
			),
		],
	);

	let HydrateValue = Hosted::TS::Function(
		"HydrateValue",
		&[Hosted::TS::Param("Value", "unknown")],
		Some("unknown"),
		&Hosted::TS::Block(&[
			Hosted::TS::If(
				&Hosted::TS::Binary(
					&Hosted::TS::Binary("Value", "===", &Hosted::TS::Null()),
					"||",
					&Hosted::TS::Binary(
						&Hosted::TS::Unary("typeof", "Value"),
						"!==",
						&Hosted::TS::Quote("object"),
					),
				),
				&Hosted::TS::Return("Value"),
				None,
			),
			Hosted::TS::Blank(),
			Hosted::TS::If(
				&Hosted::TS::Invoke_Function("Array.isArray", "Value"),
				&Hosted::TS::Return("Value.map(HydrateValue)"),
				None,
			),
			Hosted::TS::Blank(),
			Hosted::TS::Const(
				"Obj",
				Some(&RecordType),
				&Hosted::TS::As("Value", &RecordType),
			),
			Hosted::TS::Blank(),
			Hosted::TS::If(
				&StubCheck("Undefined"),
				&Hosted::TS::Return(&Hosted::TS::Undefined()),
				None,
			),
			Hosted::TS::Blank(),
			Hosted::TS::If(
				&StubCheck("Resolved"),
				&Hosted::TS::Return(&Hosted::TS::Invoke_Function(
					"Promise.resolve",
					&Hosted::TS::Invoke_Function(
						"HydrateValue",
						&Hosted::TS::Index("Obj", &Hosted::TS::Quote("Value")),
					),
				)),
				None,
			),
			Hosted::TS::Blank(),
			Hosted::TS::Const(
				"Out",
				Some(&RecordType),
				&Hosted::TS::InlineObject(&[]),
			),
			Hosted::TS::Blank(),
			Hosted::TS::ForOf(
				"[Key, Each]",
				"Object.entries(Obj)",
				&Hosted::TS::Assign(
					&Hosted::TS::Index("Out", "Key"),
					&Hosted::TS::Invoke_Function("HydrateValue", "Each"),
				),
			),
			Hosted::TS::Blank(),
			Hosted::TS::Return("Out"),
		]),
	);

	let HydrateStub = Hosted::TS::Lines(&[
		Hosted::TS::Doc(
			"The hydrated stub table: channel id → method → value.",
		),
		Hosted::TS::Export(&Hosted::TS::Function_Lines(
			"HydrateStub",
			&[Hosted::TS::Param_Default(
				"Rows",
				&Hosted::TS::Generic("ReadonlyArray", &["StubRow".to_string()]),
				"StubRows",
			)],
			Some(&NestedRecord),
			&Hosted::TS::Block(&[
				Hosted::TS::Const(
					"Out",
					Some(&NestedRecord),
					&Hosted::TS::InlineObject(&[]),
				),
				Hosted::TS::Blank(),
				Hosted::TS::ForOf(
					"Row",
					"Rows",
					&Hosted::TS::Block(&[Hosted::TS::Assign(
						&Hosted::TS::Index(
							"Out",
							&Hosted::TS::Member("Row", "Channel"),
						),
						&Hosted::TS::As(
							&Hosted::TS::Invoke_Function(
								"HydrateValue",
								&Hosted::TS::Member("Row", "Methods"),
							),
							&RecordType,
						),
					)]),
				),
				Hosted::TS::Blank(),
				Hosted::TS::Return("Out"),
			]),
		)),
	]);

	let Rendered = Hosted::TS::Document(&[
		Hosted::TS::Comment(&format!(
			"TS mirror of `IPC::ChannelStub::Table` in {Source} (single \
			 source of truth; add entries there, never here)."
		)),
		Hosted::TS::Export(&Hosted::TS::TypeAlias(
			"StubRow",
			&Hosted::TS::InlineTypeLiteral(&[
				Hosted::TS::Field("Channel", "string", false),
				Hosted::TS::Property("Methods", &RecordType),
			]),
		)),
		Hosted::TS::Export(&Hosted::TS::Const(
			"StubRows",
			Some(&Hosted::TS::Generic(
				"ReadonlyArray",
				&["StubRow".to_string()],
			)),
			&Hosted::TS::Array(&RowItems),
		)),
		Hosted::TS::DocBlock(&[
			"Turn `{\"__Stub\":\"Undefined\"}` / \
			 `{\"__Stub\":\"Resolved\",\"Value\":...}` back "
				.to_string(),
			"into `undefined` and a settled Promise.".to_string(),
		]),
		HydrateValue,
		HydrateStub,
	]);

	super::super::Table::Validate("ChannelStubMap", &Rendered)
}
