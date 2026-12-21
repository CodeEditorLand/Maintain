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

	let Target = Hosted::TS::Index("Out", &Hosted::TS::Member("Row", "Define"));

	let DevValue = Hosted::TS::Binary(
		&Hosted::TS::Binary("Value", "!==", &Hosted::TS::Quote("production")),
		"||",
		&Hosted::TS::Binary(
			&Hosted::TS::Index("Env", &Hosted::TS::Quote("TAURI_ENV_DEBUG")),
			"===",
			&Hosted::TS::Quote("true"),
		),
	);

	let DevAssign = Hosted::TS::Assign(
		&Target,
		&Hosted::TS::Call_Function_Lines("JSON.stringify", &[DevValue]),
	);

	let BuildValue = Hosted::TS::Template(
		&["", "-", ""],
		&[
			Hosted::TS::Ternary(
				&Hosted::TS::Binary(
					"Value",
					"===",
					&Hosted::TS::Quote("production"),
				),
				&Hosted::TS::Quote("PRODUCTION"),
				&Hosted::TS::Quote("DEVELOPMENT"),
			),
			Hosted::TS::Binary(
				&Hosted::TS::Index("Env", &Hosted::TS::Quote("Increment")),
				"??",
				&Hosted::TS::Quote("Unversioned"),
			),
		],
	);

	let BuildAssign = Hosted::TS::Assign(
		&Target,
		&Hosted::TS::Call_Function_Lines("JSON.stringify", &[BuildValue]),
	);

	let ElseAssign = Hosted::TS::Assign(
		&Target,
		&Hosted::TS::Invoke_Function(
			"JSON.stringify",
			&Hosted::TS::Binary(
				"Value",
				"??",
				&Hosted::TS::Member("Row", "Default"),
			),
		),
	);

	let Branch = Hosted::TS::If(
		&Hosted::TS::Binary(
			&Hosted::TS::Member("Row", "Kind"),
			"===",
			&Hosted::TS::Quote("Dev"),
		),
		&Hosted::TS::Block(&[DevAssign]),
		Some(&Hosted::TS::If(
			&Hosted::TS::Binary(
				&Hosted::TS::Member("Row", "Kind"),
				"===",
				&Hosted::TS::Quote("Build"),
			),
			&Hosted::TS::Block(&[BuildAssign]),
			Some(&Hosted::TS::Block(&[ElseAssign])),
		)),
	);

	let StringRecord = Hosted::TS::Generic(
		"Record",
		&["string".to_string(), "string".to_string()],
	);

	let EnvType = Hosted::TS::Generic(
		"Readonly",
		&[Hosted::TS::Generic(
			"Record",
			&[
				"string".to_string(),
				Hosted::TS::Union(&[
					"string".to_string(),
					"undefined".to_string(),
				]),
			],
		)],
	);

	let Resolve = Hosted::TS::Lines(&[
		Hosted::TS::Doc(
			"Resolve the define vocabulary to esbuild/Vite `define` values.",
		),
		Hosted::TS::Export(&Hosted::TS::Function_Lines(
			"ResolveDefines",
			&[Hosted::TS::Param("Env", &EnvType)],
			Some(&StringRecord),
			&Hosted::TS::Block(&[
				Hosted::TS::Const(
					"Out",
					Some(&StringRecord),
					&Hosted::TS::InlineObject(&[]),
				),
				Hosted::TS::Blank(),
				Hosted::TS::ForOf(
					"Row",
					"DefineTable",
					&Hosted::TS::Block(&[
						Hosted::TS::Const(
							"Value",
							None,
							&Hosted::TS::Index(
								"Env",
								&Hosted::TS::Member("Row", "Env"),
							),
						),
						Hosted::TS::Blank(),
						Branch,
					]),
				),
				Hosted::TS::Blank(),
				Hosted::TS::Return("Out"),
			]),
		)),
	]);

	let Rendered = Hosted::TS::Document(&[
		Hosted::TS::Comment(&format!(
			"TS mirror of `Build::Define::Table` in {Source} (single source \
			 of truth; add entries there, never here)."
		)),
		Hosted::TS::Export(&Hosted::TS::TypeAlias(
			"DefineKind",
			&Hosted::TS::Union(&[
				Hosted::TS::Quote("Dev"),
				Hosted::TS::Quote("Build"),
				Hosted::TS::Quote("Env"),
			]),
		)),
		Hosted::TS::Export(&Hosted::TS::Const(
			"DefineTable",
			Some(&Hosted::TS::Generic("ReadonlyArray", &[RowType])),
			&Hosted::TS::Array(&RowItems),
		)),
		Resolve,
	]);

	super::super::Table::Validate("Defines", &Rendered)
}
