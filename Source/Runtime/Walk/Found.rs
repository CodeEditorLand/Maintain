//! # Walk::Found: what one walk returned
//!
//! ## What this is
//!
//! The paths the visitor kept, how many entries were scanned, and how long the
//! walk took.
//!
//! ## Why it exists
//!
//! A pass that reports its own cost needs the three facts together, and a
//! caller that only wants paths reads one field. Returning them as one value
//! means the walk and its caller cannot disagree about which run the numbers
//! describe.
//!
//! ## What it refuses
//!
//! - A filtered count: `Scanned` counts every entry the walk reached,
//!   including the ones the visitor refused.
//! - A hidden order: when the caller asked for a sorted answer, `Paths` is
//!   sorted and de-duplicated before it is returned.

use std::{
	path::PathBuf,
	time::Duration,
};

/// One finished walk.
pub struct Struct {
	/// The paths the visitor kept, sorted when the caller asked.
	pub Paths:Vec<PathBuf>,

	/// How many entries the walk reached.
	pub Scanned:usize,

	/// How long the walk took.
	pub Elapsed:Duration,
}
