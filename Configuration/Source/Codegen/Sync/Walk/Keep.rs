//! # Codegen::Sync::Walk::Keep: whether the walk may enter one directory name
//!
//! ## Contract
//!
//! - `Fn(Name:&str) -> bool`: whether the walk may enter one directory name;
//!   `Runtime::Walk::Skip::Build::Fn` and `Runtime::Walk::Skip::Generated::Fn`
//!   are the skip rule.
//!
//! ## Limits
//!
//! - Does not filter by language; the caller applies
//!   `Eliminate::Contract::Language::Of::Fn` or an extension check.

/// Whether the walk may enter one directory name.
pub fn Fn(Name:&str) -> bool {

	!crate::Runtime::Walk::Skip::Build::Fn(Name)

		&& !crate::Runtime::Walk::Skip::Generated::Fn(Name)
}
