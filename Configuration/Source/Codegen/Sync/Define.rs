//! # Codegen::Sync::Define: the define mirror from Derive::Define
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact>`: read the `Build::Define::Table`
//!   constant through `Derive::Define::Extract`, render `Defines.ts` (the table
//!   plus `ResolveDefines`) and return its path and text.
//! - `MUST` sort the rows by `Define` so the mirror is independent of
//!   declaration order (mechanism: `sort_by`).
//! - `MUST` derive the rows from the syntax-aware extractor, never from a regex
//!   over the file text (mechanism: the one extract call).
//! - `MUST` refuse an empty table naming the source path (mechanism: empty
//!   check mapped to `Enum::Manifest`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not validate `Kind` against the closed union `Dev | Build | Env`
//!   beyond the TypeScript alias it emits.
//! - Does not validate the TypeScript beyond `Codegen::Table::Validate`.
//!
//! Because: the define vocabulary is one authored table, so the build can
//! render the mirror without a human running a generator.

use std::path::Path;

use crate::{
	Derive::Define::Project::Row,
	Runtime::Error::{Enum, Result::Type},
};

/// The single source of truth for the build-time define vocabulary.
const Source:&str = "Element/Common/Configuration/Source/Build/Define.rs";

/// The generated TypeScript mirror of the define vocabulary.
const Destination:&str = "Element/Wind/Source/Configuration/Defines.ts";

/// Render the build-time define mirror (table + resolver) as TypeScript.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed, the table
/// is empty, or the rendered TypeScript does not parse.
pub fn Fn(LandRoot:&Path) -> Type<super::Artefact> {
	let At = LandRoot.join(Source);

	let Text = super::Read::Fn(&At)?;

	let Rows = crate::Derive::Define::Extract::Fn(&Text, Source)
		.map_err(|Each| Enum::Manifest(Each.join("; ")))?;

	if Rows.is_empty() {
		return Err(Enum::Manifest(format!(
			"{}: no define rows found",
			At.display()
		)));
	}

	Ok(super::Artefact { Path:LandRoot.join(Destination), Text:Render(&Rows)? })
}

/// Render the build-time define mirror (table + resolver) as TypeScript.
fn Render(Rows:&[Row::Struct]) -> Type<String> {
	let mut Out = Hosted::Text::Builder::New();

	Out.Line(&Hosted::TS::Comment(&format!(
		"TS mirror of `Build::Define::Table` in {Source} (single source \
		 of truth; add entries there, never here)."
	)));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::Export(&Hosted::TS::TypeAlias(
		"DefineKind",
		&Hosted::TS::Union(&[
			Hosted::TS::Quote("Dev"),
			Hosted::TS::Quote("Build"),
			Hosted::TS::Quote("Env"),
		]),
	)));

	Out.Line(&Hosted::TS::Blank());

	let RowType = Hosted::TS::TypeLiteral(&[
		Hosted::TS::Field("Define", "string", false),
		Hosted::TS::Field("Env", "string", false),
		Hosted::TS::Field("Default", "string", false),
		Hosted::TS::Field("Kind", "DefineKind", false),
	]);

	let mut Sorted:Vec<&Row::Struct> = Rows.iter().collect();

	Sorted.sort_by(|Left, Right| Left.Define.cmp(&Right.Define));

	let RowItems:Vec<String> = Sorted
		.iter()
		.map(|Each| {
			Hosted::TS::InlineObject(&[
				Hosted::TS::Property(
					"Define",
					&Hosted::TS::Quote(&Each.Define),
				),
				Hosted::TS::Property("Env", &Hosted::TS::Quote(&Each.Env)),
				Hosted::TS::Property(
					"Default",
					&Hosted::TS::Quote(&Each.Default),
				),
				Hosted::TS::Property("Kind", &Hosted::TS::Quote(&Each.Kind)),
			])
		})
		.collect();

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Const(
		"DefineTable",
		Some(&format!("ReadonlyArray<{RowType}>")),
		&Hosted::TS::Array(&RowItems),
	)));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::Doc(
		"Resolve the define vocabulary to esbuild/Vite `define` values.",
	));

	let DevAssign = Hosted::TS::Assign(
		"Out[Row.Define]",
		"JSON.stringify(\n\tValue !== \"production\" || \
		 Env[\"TAURI_ENV_DEBUG\"] === \"true\",\n)",
	);

	let BuildAssign = Hosted::TS::Assign(
		"Out[Row.Define]",
		"JSON.stringify(\n\t`${Value === \"production\" ? \"PRODUCTION\" : \
		 \"DEVELOPMENT\"}-${Env[\"Increment\"] ?? \"Unversioned\"}`,\n)",
	);

	let ElseAssign = Hosted::TS::Assign(
		"Out[Row.Define]",
		"JSON.stringify(Value ?? Row.Default)",
	);

	let Branch = Hosted::TS::If(
		"Row.Kind === \"Dev\"",
		&Hosted::TS::Block(&[DevAssign]),
		Some(&Hosted::TS::If(
			"Row.Kind === \"Build\"",
			&Hosted::TS::Block(&[BuildAssign]),
			Some(&Hosted::TS::Block(&[ElseAssign])),
		)),
	);

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Method(
		"function ResolveDefines(\n\tEnv: Readonly<Record<string, \
	                 string | undefined>>,\n): Record<string, string>",
		Some(&Hosted::TS::Block(&[
			Hosted::TS::Const("Out", Some("Record<string, string>"), "{}"),
			Hosted::TS::Blank(),
			Hosted::TS::ForOf(
				"Row",
				"DefineTable",
				&Hosted::TS::Block(&[
					Hosted::TS::Const("Value", None, "Env[Row.Env]"),
					Hosted::TS::Blank(),
					Branch,
				]),
			),
			Hosted::TS::Blank(),
			Hosted::TS::Return("Out"),
		])),
	)));

	let Rendered = Out.Finish();

	super::super::Table::Validate("Defines", &Rendered)
}
