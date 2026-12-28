//! # Codegen::Generator::DirectoryFence::Target: one per-owner directory fence projection
//!
//! ## Contract
//!
//! - `Struct`: one generated fence file: its repository-relative `Path`, its
//!   module-doc `Header`, the `Visibility` of its `Const` list, and whether it
//!   also emits the `Wrapper` `Fn(Name) -> bool` predicate.
//!
//! ## Limits
//!
//! - Plain data: carries no name list; the shared `Runtime::Walk::Skip`
//!   categories own the names.

/// One per-owner directory fence projection.
pub(super) struct Struct {

	/// Repository-relative path of the generated fence file.
	pub(super) Path:&'static str,

	/// First `//! # ...` module-doc line of the generated file.
	pub(super) Header:&'static str,

	/// Visibility prefix of the generated `Const` list.
	pub(super) Visibility:&'static str,

	/// Whether the generated file also exposes `pub fn Fn(Name:&str) -> bool`.
	pub(super) Wrapper:bool,
}
