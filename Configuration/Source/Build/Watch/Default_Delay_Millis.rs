//! # Build::Watch::Default_Delay_Millis: one authored watch-loop constant
//!
//! ## Contract
//!
//! - `Const`: the former `Watch::Default_Delay_Millis` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Default debounce delay of one watch scope in milliseconds.
pub const Const: u64 = 250;


use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
