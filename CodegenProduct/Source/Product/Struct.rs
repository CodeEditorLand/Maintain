//! # CodegenProduct::Product::ServerProduct: the product document as text and as parsed data
//!
//! ## Contract
//!
//! - `CodegenProductProduct`: the product document as `Path`, the `Text` it was
//!   read from and the parsed `Data`.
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
pub struct CodegenProductProduct {
	/// The absolute path of the file.
	pub Path: PathBuf,

	/// The text the file held when it was read.
	pub Text: String,

	/// The parsed document, which a write replaces wholesale.
	pub Data: serde_json::Value,
}

/// Validates one CodegenProductProduct row: Text is required.
pub fn Validate_CodegenProductProduct(
	Body: &CodegenProductProduct,
) -> Result<(), String> {
	if Body.Text.trim().is_empty() {
		return Err(String::from(
			"CodegenProductCodegenProductProduct: Text is required",
		));
	}

	Ok(())
}

// Canonical CodegenProductCodegenProductProduct Container kind (`Body =
// Struct`).
Carrier::Define_Container_Kind!(
	CodegenProductProductKind,
	"CodegenProductCodegenProductProduct",
	CodegenProductProduct,
	Columns = ["Path", "Text", "Data"],
	Validate = Validate_CodegenProductProduct
);

/// Canonical Container row for one CodegenProductProduct.
pub type CodegenProductProductContainer =
	Carrier::Row<CodegenProductProductKind>;

impl CodegenProductProduct {
	/// Wraps this CodegenProductProduct row as one canonical Container row.
	pub fn As_Container(&self) -> CodegenProductProductContainer {
		CodegenProductProductContainer::From_Body(
			format!("CodegenProductCodegenProductProduct:{}", self.Text),
			self.clone(),
		)
	}
}

use std::path::PathBuf;
