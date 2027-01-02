//! # ValidateModel::Parse::TypeScript::Runtime::Runtime_Ts_Hit: leaf

/// One runtime TypeScript parse/transpile pattern hit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Pattern id, spelled like the JavaScript validator's ids.
	pub ID: String,

	/// Byte offset in the parsed text.
	pub Index: usize,
}
