//! # CodegenSync::Sync::Mirror::Pairs: the sorted TypeScript-name/wire pairs of one macro table
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Source:&str, Macro:&str, Kind:&str, Aliases:&[(&str,
//!   &str)]) -> Type<Vec<(String, String)>>`: read the macro table through
//!   `Rows::Fn`, apply `Name::Fn` to each variant and sort the pairs by wire
//!   name, then TypeScript name so the mirror is independent of declaration
//!   order.
//! - `MUST` read the table through the syntax-aware extractor, never a regex
//!   over the file text (mechanism: the one `Rows::Fn` call).
//! - `MUST NOT` write; the caller owns the dry-run and write decision.
//!
//! ## Limits
//!
//! - Handles only a `Variant => "wire",` macro table.

/// Read one macro table into sorted TypeScript-name/wire pairs.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed or the
/// table is empty.
pub fn Fn(
	LandRoot: &Path,

	Source: &str,

	Macro: &str,

	Kind: &str,

	Aliases: &[(&str, &str)],
) -> ErrorResultType<Vec<(String, String)>> {
	let Events = super::Rows::Fn(LandRoot, Source, Macro, Kind)?;

	let mut Pairs: Vec<(String, String)> = Events
		.iter()
		.map(|Each| {
			(
				::DeriveChannel::Channel::Project::Name::Fn(
					&Each.Variant,
					Aliases,
				),
				Each.Wire.clone(),
			)
		})
		.collect();

	Pairs.sort_by(|Left, Right| {
		Left.1.cmp(&Right.1).then_with(|| Left.0.cmp(&Right.0))
	});

	Ok(Pairs)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
