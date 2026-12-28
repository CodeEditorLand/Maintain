//! # Console::Store_Path: Resolve the store path: the explicit argument, or `Target/Knowledge.redb`
//!
//! ## Contract
//!
//! - `Fn`: Resolve the store path: the explicit argument, or
//!   `Target/Knowledge.redb`
//!
//! ## Limits
//!
//! - One leaf of `Console`; the parent module owns the shared contract.

/// Resolve the store path: the explicit argument, or `Target/Knowledge.redb`
/// under the Land root.
pub fn Fn(Store:Option<String>) -> Result<PathBuf, String> {

	match Store {
		Some(Each) => Ok(PathBuf::from(Each)),

		None => {
			let LandRoot = crate::Runtime::Root::Fn::Fn()
				.map_err(|_| String::from("resolve the Land root"))?;

			Ok(LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const))
		},
	}
}

use std::{
	io::{BufRead, Write},
	path::PathBuf,
};
