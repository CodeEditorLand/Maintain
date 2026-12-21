//! # Codegen::Sync::Mirror: one Rust macro table rendered as a TypeScript mirror
//!
//! ## Contract
//!
//! - `Request`: the strings one table mirror needs: `Source` (the Rust file),
//!   `Destination` (the TypeScript mirror), `Macro` (the declaring macro),
//!   `Aliases` (the Rust-to-TypeScript spelling pairs), `Kind` (the empty-table
//!   label), `Tag` (the validator label) and `Tail` (the `satisfies` type).
//! - `Rows(LandRoot, Source, Macro, Kind) -> Type<Vec<Event::Struct>>`: read
//!   the macro table through `Derive::Channel::Extract::Fn` and refuse an empty
//!   table naming the source.
//! - `Fn(LandRoot, Request) -> Type<Artefact>`: read the rows, apply the
//!   aliases, render through `Codegen::Table::Render` and validate with
//!   `Codegen::Table::Validate`.
//! - `Name(Variant:&str, Aliases:&[(&str, &str)]) -> String`: the TypeScript
//!   property spelling of one Rust variant.
//! - `MUST` sort the pairs by wire name, then variant, so the mirror is
//!   independent of declaration order (mechanism: `sort_by`).
//! - `MUST` read the table through the syntax-aware extractor, never a regex
//!   over the file text (mechanism: the one `Derive::Channel::Extract::Fn`
//!   call).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Handles only a `Variant => "wire",` macro table; a mirror of another shape
//!   has its own module.
//! - Does not verify the Common `*TablesAgree` test's alias list; the test
//!   remains the cross-check.
//!
//! Because: `Channel.ts` and `SkyEvent.ts` are the same projection over two
//! tables, so the extract-render-validate path lives once.

use std::path::Path;

use crate::{
	Derive::Channel::Project::Event,
	Runtime::Error::{Enum, Result::Type},
};

/// What one table mirror needs to render.
pub struct Request<'a> {
	/// The Rust file that declares the table.
	pub Source:&'a str,

	/// The TypeScript file the mirror is written to.
	pub Destination:&'a str,

	/// The macro that declares the variant-to-wire table.
	pub Macro:&'a str,

	/// The Rust-to-TypeScript spelling pairs.
	pub Aliases:&'a [(&'a str, &'a str)],

	/// The empty-table label (`channel`, `Sky event`).
	pub Kind:&'a str,

	/// The validator label (`Channel`, `SkyEvent`).
	pub Tag:&'a str,

	/// The `satisfies` type the mirror carries.
	pub Tail:&'a str,
}

/// Read one macro table and refuse an empty result naming the source.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed or the
/// table is empty.
pub fn Rows(
	LandRoot:&Path,

	Source:&str,

	Macro:&str,

	Kind:&str,
) -> Type<Vec<Event::Struct>> {
	let At = LandRoot.join(Source);

	let Text = super::Read::Fn(&At)?;

	let Events = crate::Derive::Channel::Extract::Fn(&Text, Source, Macro)
		.map_err(|Each| Enum::Manifest(Each.join("; ")))?;

	if Events.is_empty() {
		return Err(Enum::Manifest(format!(
			"{}: no {} rows found",
			At.display(),
			Kind
		)));
	}

	Ok(Events)
}

/// Render one macro table as a TypeScript mirror.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed, the table
/// is empty, or the rendered TypeScript does not parse.
pub fn Fn(LandRoot:&Path, Request:Request<'_>) -> Type<super::Artefact> {
	let Events = Rows(LandRoot, Request.Source, Request.Macro, Request.Kind)?;

	let mut Pairs:Vec<(String, String)> = Events
		.iter()
		.map(|Each| (Name(&Each.Variant, Request.Aliases), Each.Wire.clone()))
		.collect();

	Pairs.sort_by(|Left, Right| {
		Left.1.cmp(&Right.1).then_with(|| Left.0.cmp(&Right.0))
	});

	let Rendered = super::super::Table::Validate(
		Request.Tag,
		&super::super::Table::Render(Request.Source, &Pairs, Request.Tail),
	)?;

	Ok(super::Artefact {
		Path:LandRoot.join(Request.Destination),

		Text:Rendered,
	})
}

/// The TypeScript property spelling of one Rust variant.
pub fn Name(Variant:&str, Aliases:&[(&str, &str)]) -> String {
	Aliases
		.iter()
		.find(|(RustName, _)| *RustName == Variant)
		.map(|(_, TSName)| (*TSName).to_string())
		.unwrap_or_else(|| Variant.to_string())
}
