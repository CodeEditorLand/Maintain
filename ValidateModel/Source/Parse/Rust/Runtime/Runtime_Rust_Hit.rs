//! # ValidateModel::Parse::Rust::Runtime::Runtime_Rust_Hit: leaf

/// One runtime Rust call/path hit with its 1-based line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Pattern id, spelled like the JavaScript validator's ids.
	pub ID: String,

	/// 1-based line number from the syn/proc-macro2 span.
	pub Line: usize,
}
