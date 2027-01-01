//! # Verify::Replay::Divergence: one file that differs between the two trees
//!
//! ## Contract
//!
//! - `ReplayDivergence`: one file that differs between the two trees: `Path`,
//!   `A` and `B`.
//!
//! ## Limits
//!
//! - A plain data shape; `Fn::Fn` fills it.

/// One file that differs between the two trees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayDivergence {
	/// The tree-relative path, normalised to `/`.
	pub Path: String,

	/// The digest in the first tree, or `absent`.
	pub A: String,

	/// The digest in the second tree, or `absent`.
	pub B: String,
}
