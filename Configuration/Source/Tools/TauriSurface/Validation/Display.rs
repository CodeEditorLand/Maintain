//! # Tools::TauriSurface::Validation::Display: render a JSON value the way JavaScript's `String(value)` would for the values used in diagnostics.
//!
//! ## Contract
//!
//! - `Fn`: Render a JSON value the way JavaScript's `String(value)` would for
//!   the values used in diagnostics.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Render a JSON value the way JavaScript's `String(value)` would for the
/// values used in diagnostics.
pub(in crate::Tools::TauriSurface) fn Fn(Value: &serde_json::Value) -> String {
	match Value {
		serde_json::Value::String(Text) => Text.clone(),

		serde_json::Value::Null => "null".to_string(),

		serde_json::Value::Bool(Flag) => Flag.to_string(),

		serde_json::Value::Number(Number) => Number.to_string(),

		Other => Other.to_string(),
	}
}
