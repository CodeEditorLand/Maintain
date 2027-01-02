//! # Scenario::Assertion::Selector: the closed JSON path selector vocabulary
//!
//! ## Contract
//!
//! - `Enum`: the former private `Selector` enum verbatim.
//!
//! ## Limits
//!
//! - Internal path selector only.

/// One bracket selector in a JSON path.
pub(super) enum Enum {
	/// Numeric array index.
	Index(usize),

	/// Array filter returning the matching sub-array.
	Filter {
		/// Object key or `value` for primitive elements.
		Key: String,

		/// Expected scalar spelling.
		Expected: String,
	},
}

