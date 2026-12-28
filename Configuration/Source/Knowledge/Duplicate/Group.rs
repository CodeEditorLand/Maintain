//! # Knowledge::Duplicate::Group: one digest claimed by more than one key
//!
//! ## Contract
//!
//! - `Struct`: one digest claimed by more than one key: `Digest` and `Keys`.
//!
//! ## Limits
//!
//! - A plain data shape; `Fn::Fn` fills it.

/// One digest claimed by more than one key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The digest shared by more than one key.
	pub Digest:String,

	/// Every artefact key claiming that digest, sorted.
	pub Keys:Vec<String>,
}
