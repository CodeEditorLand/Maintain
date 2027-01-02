//! # Tools::TauriSurface::Mime::Validate: validate the static MIME table: unique, ASCII-sorted, canonical rows.
//!
//! ## Contract
//!
//! - `Fn`: Validate the static MIME table: unique, ASCII-sorted, canonical
//!   rows.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Validate the static MIME table: unique, ASCII-sorted, canonical rows.
pub fn Fn(Rows: &[MIMERow]) -> Vec<String> {
	let mut Errors = Vec::new();

	let mut Seen = BBTreeSet::new();

	let ExtensionRegex = Hosted::Regex::Compile::Fn(r"^[a-z0-9]+$")
		.expect("extension regex is valid");

	let MediaTypeRegex = Hosted::Regex::Compile::Fn(
		r"^[a-z0-9][a-z0-9.+-]*/[a-z0-9][a-z0-9.+-]*(?:;\s*charset=[a-z0-9-]+)?$",
	)
	.expect("media type regex is valid");

	for Row in Rows {
		if !ExtensionRegex.is_match(&Row.Extension) {
			Errors.push(format!(
				"MIME extension \"{}\" must be lowercase alphanumeric",
				Row.Extension
			));
		}

		if !Seen.insert(Row.Extension.clone()) {
			Errors.push(format!(
				"duplicate MIME extension \"{}\"",
				Row.Extension
			));
		}

		if !MediaTypeRegex.is_match(&Row.MediaType) {
			Errors.push(format!(
				"MIME type \"{}\" for \".{}\" is not canonical",
				Row.MediaType, Row.Extension
			));
		}
	}

	let mut Sorted = Rows.to_vec();

	Sorted.sort_by(|Left, Right| Left.Extension.cmp(&Right.Extension));

	if Sorted
		.iter()
		.zip(Rows.iter())
		.any(|(Sorted, Actual)| Sorted.Extension != Actual.Extension)
	{
		Errors.push(
			"MIME rows must be sorted by extension so lookups can binary-search"
				.to_string(),
		);
	}

	Errors
}

use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface::Mime::MIMERow::Struct as MIMERow;
