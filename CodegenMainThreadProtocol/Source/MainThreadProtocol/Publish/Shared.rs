//! # CodegenMainThreadProtocol::MainThreadProtocol::Publish::Shared: publish typed MainThreadProtocol rows through the shared derived store
//!
//! ## Contract
//!
//! - `Fn(StorePath:&Path, Rows:&[Store::Derived::Row::DerivedRowType]) ->
//!   Result<usize, String>`: publish the rows through `Publish::Explicit::Fn`.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Publish`; the
//!   parent module owns the shared contract.

/// Publish typed MainThreadProtocol rows to the shared derived store.
pub fn Fn(
	StorePath: &Path,

	Rows: &[Store::Derived::Row::DerivedRowType],
) -> Result<usize, String> {
	Publish_To(StorePath, Rows)
}

use std::path::Path;

use crate::MainThreadProtocol::Publish::Explicit::Fn as Publish_To;
