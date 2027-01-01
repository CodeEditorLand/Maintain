//! # CodegenProduct::Product::Merge::Render: serialise a document with tab indentation
//!
//! ## Contract
//!
//! - `Fn(Data:&serde_json::Value) -> Type<String>`: serialise a document with
//!   tab indentation and one trailing newline.
//!
//! ## Limits
//!
//! - Refuses a serialisation failure as `Enum::Manifest`.

/// Serialise a document with tab indentation and one trailing newline.
pub fn Fn(Data:&serde_json::Value) -> ErrorResultType<String> {

	let mut Text = Tabular::Record::JSON::Encode::Tabbed::Fn(Data)
		.map_err(RuntimeErrorEnum::Manifest)?;

	Text.push('\n');

	Ok(Text)
}

use ::Generator::Runtime::Error::{RuntimeErrorEnum, Result::ErrorResultType};
