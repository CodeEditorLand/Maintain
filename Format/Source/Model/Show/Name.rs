//! # Format::Model::Show::Name: The word a line prints for one pass: the word `--Only` accepts.
//!
//! ## Contract
//!
//! - `Fn`: The word a line prints for one pass: the word `--Only` accepts, read
//!   from the `Name` column of the pass declaration row (`Kind::Pass::Rows`).
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Show`; the parent module owns the shared
//!   contract. The row column and clap's `#[value(name)]` come from the same
//!   declaration literal.

/// The word a line prints for one pass: the word `--Only` accepts.
pub fn Fn(Pass: &Kind::FormatKindEnum) -> String {
	match Pass.Row() {
		Some(Each) => Each.Name.to_string(),

		None => String::new(),
	}
}

use crate::Kind;
