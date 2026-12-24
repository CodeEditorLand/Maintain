//! # Test::Identity::Derivation::Support::Vector: The vector file, of which only the cases are read.

use serde::Deserialize;

/// The vector file, of which only the cases are read.
#[derive(Deserialize)]
pub(crate) struct Struct {
	/// Every case in the file, in file order.
	pub(crate) Cases:Vec<crate::Support::Case::Struct>,
}
