//! # Derive::Implementation::Surface::ManualTile: The manual tile file for one surface, when it exists.
//!
//! ## Contract
//!
//! - `Fn`: The manual tile file for one surface, when it exists.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Surface`; the parent module owns the
//!   shared contract.

/// The manual tile file for one surface, when it exists.
pub(crate) fn Fn(LandRoot:&Path, Surface:&str) -> Option<String> {
	let Relative = match Surface.strip_prefix("VSCodeAPI/") {
		Some(Rest) => format!("{}/{Rest}.rs", VSCodeAPI_Directory),

		None => {
			match Surface.strip_prefix("ExtHostRPC/") {
				Some(Rest) => {
					format!("{}/{Rest}.rs", ExtHostRPC_Directory)
				},

				None => return None,
			}
		},
	};

	match LandRoot.join(&Relative).is_file() {
		true => Some(Relative),

		false => None,
	}
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Declared::{
	ExtHostRPC_Directory,
	VSCodeAPI_Directory,
};
