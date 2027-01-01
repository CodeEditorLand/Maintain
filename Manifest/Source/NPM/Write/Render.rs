//! # Manifest::NPM::Write::Render: Serialise a document with tab indentation and one trailing newline.
//!
//! ## Contract
//!
//! - `Fn`: Serialise a document with tab indentation and one trailing newline.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::NPM::Write`; the parent module owns the shared
//!   contract.

/// Serialise a document with tab indentation and one trailing newline.
pub fn Fn(Data:&serde_json::Value) -> ErrorResultType<String> {

	let mut Text = Tabular::Record::JSON::Encode::Tabbed::Fn(Data)
		.map_err(RuntimeErrorEnum::Manifest)?;

	Text.push('\n');

	Ok(Text)
}

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
