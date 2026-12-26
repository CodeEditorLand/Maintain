//! # Knowledge::Claim::Declare_All: declare every declared claim
//!
//! ## Contract
//!
//! - `Fn(Store) -> Result<usize, String>`: declares the static
//!   `Declared::Const` table and returns how many it declared.
//!
//! ## Limits
//!
//! - Returns the first error from `Declare::Fn`.

/// Declare every declared claim into the store.
///
/// # Errors
///
/// Returns the first error from `Declare`.
pub fn Declare_All(Store:&Path) -> Result<usize, String> {

	let mut Count = 0usize;

	for &(Element, From, Kind, Variant) in Declared::Const {
		super::Declare::Declare(Store, Element, From, Kind, Variant)?;

		Count += 1;
	}

	Ok(Count)
}

use std::path::Path;

use super::Declared;
