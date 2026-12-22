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
//! - `MUST` render through the sibling `Defines.ts` template compiled by
//!   `Compile::Template!`, substituting `__SOURCE__` and `__ROWS__` (mechanism:
//!   one `Hosted::Template::Apply` call).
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

/// Tracks the TypeScript template so cargo rebuilds when it changes.
const _Template_Source:&str = include_str!("Defines.ts");

/// Compiled `Defines.ts` template (Rest, build time).
const Template:&str =
	Compile::Template!("Configuration/Source/Codegen/Sync/Defines.ts");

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

	let mut Sorted:Vec<&Row::Struct> = Rows.iter().collect();

	Sorted.sort_by(|Left, Right| Left.Define.cmp(&Right.Define));

	let RowItems:Vec<String> = Sorted
		.iter()
		.map(|Each| {
			Hosted::TS::InlineObject::Fn(&[
				Hosted::TS::Property::Fn(
					"Define",

					&Hosted::TS::Quote::Fn(&Each.Define),
				),

				Hosted::TS::Property::Fn(
					"Env",

					&Hosted::TS::Quote::Fn(&Each.Env),
				),

				Hosted::TS::Property::Fn(
					"Default",

					&Hosted::TS::Quote::Fn(&Each.Default),
				),

				Hosted::TS::Property::Fn(
					"Kind",

					&Hosted::TS::Quote::Fn(&Each.Kind),
				),
			])
		})
		.collect();

	let Rows_Text = Hosted::Template::Items::Fn(&RowItems, "\t");

	let Rendered = Hosted::Template::Apply::Fn(
		Template,

		&[("__SOURCE__", Source), ("__ROWS__", &Rows_Text)],
	);

	super::super::Table::Validate("Defines", &Rendered)
}
