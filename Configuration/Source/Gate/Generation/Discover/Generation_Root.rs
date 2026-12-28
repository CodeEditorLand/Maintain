//! # Gate::Generation::Discover::Generation_Root: Resolve the Land root for one generation check.
//!
//! ## Contract
//!
//! - `Fn`: Resolve the Land root for one generation check.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Discover`; the parent module owns the
//!   shared contract.

/// Resolve the Land root for one generation check.
pub fn Fn() -> Result<PathBuf, String> {

	crate::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
