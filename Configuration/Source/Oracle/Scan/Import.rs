//! # Oracle::Scan::Import: one imported module and the names taken from it
//!
//! ## Contract
//!
//! - `Struct`: one imported module and the names taken from it.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Scan`; the parent module owns the shared contract.

/// One imported module and the names taken from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Struct {

	/// The module specifier string.
	pub Specifier:String,

	/// The imported names; defaults are `default:<name>` and namespaces
	/// `*:<name>`.
	pub Names:Vec<String>,

	/// Whether the import is type-only.
	pub TypeOnly:bool,
}

use serde::Serialize;
