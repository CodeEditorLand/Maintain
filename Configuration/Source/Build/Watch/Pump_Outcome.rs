//! # Build::Watch::Pump_Outcome: the watch pump outcome vocabulary
//!
//! ## Contract
//!
//! - `Enum`: the former `Watch::Pump_Outcome` enum and variants verbatim.
//!
//! ## Limits
//!
//! - Value vocabulary only.

/// What one `Loop::Pump` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {
	/// Nothing aged yet; re-arm from `Loop::Arm_After`.
	Pending,

	/// A stale timer generation was rejected.
	Stale,

	/// The watch scope was disposed.
	Closed,

	/// Aged events were normalized, mapped and run.
	Ready {
		/// The normalized changed-file batch.
		Batch: Batch,

		/// The mapped and executed plan result.
		Result: Result<Report, String>,
	},
}


use super::Batch::Struct as Batch;
use super::Report::Struct as Report;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
