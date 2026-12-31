//! # Release::Bump::Source::Parse: Parse one manifest as a document that keeps its comments and order.

/// Parse one manifest as a document that keeps its comments and order.
pub fn Fn(Text:&str, At:&Path) -> ErrorResultType<DocumentMut> {
	Text.parse::<DocumentMut>()
		.map_err(|Cause| RuntimeErrorEnum::Manifest(format!("{}: {}", At.display(), Cause)))
}

use std::path::Path;

use toml_edit::{
	DocumentMut,
	Value,
	value,
};

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
