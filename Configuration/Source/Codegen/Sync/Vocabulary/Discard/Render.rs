//! # Codegen::Sync::Vocabulary::Discard::Render: render the discard vocabulary as tab-indented JSON
//!
//! ## Contract
//!
//! - `Fn(Found:&[Record::Struct]) -> Type<String>`: render the discard
//!   vocabulary as tab-indented JSON through
//!   `Tabular::Record::JSON::Encode::Tabbed::Fn` and one trailing line through
//!   `Hosted::Text::Builder::Struct`.
//! - `MUST NOT` write; the caller owns the dry-run and write decision.

/// Render the discard vocabulary as tab-indented JSON.
pub fn Fn(Found:&[Record::Struct]) -> Type<String> {

	let Document = Catalog {
		Reasons:Found,

		Source:super::Constants::Producer::Const,

		Total:Found.len(),
	};

	let Text = Tabular::Record::JSON::Encode::Tabbed::Fn(&Document)
		.map_err(|Cause| Enum::Manifest(Cause))?;

	let mut Builder = Hosted::Text::Builder::Struct::New();

	Builder.Line(&Text);

	Ok(Builder.Finish())
}

use crate::{
	Derive::Discard::Project::Record,
	Runtime::Error::{Enum, Result::Type},
};

use super::Catalog::Struct as Catalog;
