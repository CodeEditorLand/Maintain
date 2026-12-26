//! # Verify::Replay::Report: the result of one comparison
//!
//! ## Contract
//!
//! - `Struct`: the result of one comparison: `Identical`, `Compared`,
//!   `Divergences` and `Truncated`.
//!
//! ## Limits
//!
//! - A plain data shape; `Fn::Fn` fills it.

/// The result of one comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// True when every relative path exists in both trees with equal
	/// bytes.
	pub Identical:bool,

	/// How many paths were compared (the union of both trees).
	pub Compared:usize,

	/// The divergences found, up to `Cap::Const`.
	pub Divergences:Vec<Divergence::Struct>,

	/// True when more divergences exist than were recorded.
	pub Truncated:bool,
}

use super::Divergence;
