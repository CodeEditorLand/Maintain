//! # Query::Demand::Evaluation::Dependency: one imported module carried into the tracked lowering
//!
//! ## Contract
//!
//! - `Struct`: the repository-relative locator, the pinned text and the
//!   exported class names the demand's module imports from it.
//!
//! ## Limits
//!
//! - The text is read at the pinned revision before the tracked function runs;
//!   the tracked lowering never performs Git I/O.

/// One imported module carried into the tracked lowering.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub(in crate::Query::Demand) struct Struct {

	/// The repository-relative locator of the imported module.
	pub Path:String,

	/// The pinned source text of the imported module.
	pub Text:String,

	/// The exported class names imported from this module.
	pub Names:Vec<String>,
}

use serde::{Deserialize, Serialize};
