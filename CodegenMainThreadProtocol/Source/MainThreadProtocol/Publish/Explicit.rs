//! # CodegenMainThreadProtocol::MainThreadProtocol::Publish::Explicit: publish typed MainThreadProtocol rows to an explicit store path
//!
//! ## Contract
//!
//! - `Fn(StorePath:&Path, Rows:&[Store::Derived::Row::DerivedRowType]) ->
//!   Result<usize, String>`: publish the rows through
//!   `Store::Derived::Publish::Fn` at the explicit store path.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Publish`; the
//!   parent module owns the shared contract.

/// Publish typed MainThreadProtocol rows to an explicit store path.
pub fn Fn(
	StorePath: &Path,

	Rows: &[Store::Derived::Row::DerivedRowType],
) -> Result<usize, String> {
	Store::Derived::Publish::Fn(StorePath, Rows)
}

use std::path::Path;
