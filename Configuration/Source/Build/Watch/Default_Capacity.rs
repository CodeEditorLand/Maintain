//! # Build::Watch::Default_Capacity: one authored watch-loop constant
//!
//! ## Contract
//!
//! - `Const`: the former `Watch::Default_Capacity` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Default bounded pending-path capacity of one watch scope.
pub const Const: usize = 4096;


use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
