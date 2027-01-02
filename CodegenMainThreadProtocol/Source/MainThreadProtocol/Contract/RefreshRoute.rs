//! # CodegenMainThreadProtocol::MainThreadProtocol::Contract::RefreshRoute: validate one refresh route object
//!
//! ## Contract
//!
//! - `Fn(Key:&str, Route:&Value, Errors:&mut Vec<String>)`: require an object
//!   with non-empty `Feature`, `SkyChannel` and `MountainEffect` strings and
//!   append each refusal to `Errors`.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Contract`; the
//!   parent module owns the shared contract.

/// Validate one refresh route object.
pub fn Fn(Key: &str, Route: &Value, Errors: &mut Vec<String>) {
	if !Route.is_object() {
		Errors.push(format!(
			"Ownership.RefreshRoutes.{Key}: Refresh must be an object with Feature, SkyChannel and MountainEffect"
		));

		return;
	}

	for Field in ["Feature", "SkyChannel", "MountainEffect"] {
		if Str(Route, Field).is_empty() {
			Errors.push(format!(
				"Ownership.RefreshRoutes.{Key}: {Field} must be a non-empty string"
			));
		}
	}
}

use serde_json::Value;

use crate::MainThreadProtocol::Derive::Field::Str::Fn as Str;
