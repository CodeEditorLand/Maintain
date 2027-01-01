//! # CodegenIdentity::Identity::Render::Pretty: one JSON value in the crate's two-space form
//!
//! ## Contract
//!
//! - `Fn(Value:&serde_json::Value) -> Type<String>`: one JSON value in the
//!   crate's two-space form.

/// One JSON value in the crate's two-space form.
pub fn Fn(Value:&serde_json::Value) -> ErrorResultType<String> {

	serde_json::to_string_pretty(Value)
		.map_err(|Cause| RuntimeErrorEnum::Manifest(Cause.to_string()))
}

use ::Generator::Runtime::Error::{RuntimeErrorEnum, Result::ErrorResultType};
