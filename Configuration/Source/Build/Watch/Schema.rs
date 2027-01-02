//! # Build::Watch::Schema: one authored watch-loop constant
//!
//! ## Contract
//!
//! - `Const`: the former `Watch::Schema` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Schema tag of the serialized watch plan.
pub const Const: &str = "Land.WatchPlan/1";


use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
