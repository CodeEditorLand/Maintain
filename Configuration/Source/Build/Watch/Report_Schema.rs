//! # Build::Watch::Report_Schema: one authored watch-loop constant
//!
//! ## Contract
//!
//! - `Const`: the former `Watch::Report_Schema` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Schema tag of the watch cycle report (`Report::To_JSON` / `To_JSONL`).
pub const Const: &str = "Land.WatchReport/1";


use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
