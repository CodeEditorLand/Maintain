//! # CodegenProduct::Product::Read: read `product.json`, or refuse it
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Struct::CodegenProductProduct>`: read
//!   `Element/Sky/Public/product.json` and return its path, text and parsed
//!   value.
//! - `MUST` parse strict JSON (mechanism: `serde_json::from_str`).
//! - Refuses a missing or unreadable file and a parse failure with
//!   `Enum::Manifest` naming the path (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not validate the document's schema or required fields.
//! - Does not write the document.
//!
//! Because: the identity generator and the merge must see the same file and
//! the same strict-JSON rule.

/// Read `product.json`, or refuse when it is not strict JSON.
///
/// # Errors
///
/// Returns `Enum::Manifest` naming the path when the file cannot be read or
/// parsed.
pub fn Fn(LandRoot: &Path) -> ErrorResultType<CodegenProductProduct> {
	let At = LandRoot
		.join(Common::Profile::Layout::Manifest::ProductManifest::Const);

	let Text = fs::read_to_string(&At).map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	let Data = serde_json::from_str(&Text).map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	Ok(CodegenProductProduct { Data, Path: At, Text })
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use super::Struct::CodegenProductProduct;
