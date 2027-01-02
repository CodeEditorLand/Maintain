//! # Build::Watch::Maximum_Path_Length: one authored watch-loop constant
//!
//! ## Contract
//!
//! - `Const`: the former `Watch::Maximum_Path_Length` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Maximum normalized root-relative path length admitted into a batch.
pub const Const: usize = 1024;


use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
