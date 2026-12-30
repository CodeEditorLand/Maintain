//! # CodegenProduct::Product::Struct: the product document as text and as parsed data
//!
//! ## Contract
//!
//! - `Struct`: the product document as `Path`, the `Text` it was read from and
//!   the parsed `Data`.
//! - `MUST` keep the original text and parsed value together so an unchanged
//!   write can be skipped and unknown keys survive a round trip (mechanism: the
//!   three fields and `Merge`'s text comparison).
//!
//! ## Limits
//!
//! - Does not model a typed schema: `Data` is a generic JSON value, so a field
//!   Land does not model is written back untouched.
//! - Does not parse the document itself; `Read` owns the strict-JSON rule and
//!   `Merge` owns the write.

/// The product document as text and as parsed data.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The absolute path of the file.
	pub Path:PathBuf,

	/// The text the file held when it was read.
	pub Text:String,

	/// The parsed document, which a write replaces wholesale.
	pub Data:serde_json::Value,
}

use std::path::PathBuf;
