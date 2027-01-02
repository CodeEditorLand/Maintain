//! # StateAuthority::Derived::Publish_To: publish typed StateAuthority rows to an explicit store path

/// Publish typed StateAuthority rows to an explicit store path.
pub fn Fn(
	StorePath: &std::path::Path,

	Output: &Output,
) -> Result<usize, String> {
	let Rows = Rows(Output);

	Store::Derived::Publish::Fn(StorePath, &Rows)
}

use crate::Derived::Rows::Fn as Rows;
use crate::Model::Report::Output::Struct::Struct as Output;
