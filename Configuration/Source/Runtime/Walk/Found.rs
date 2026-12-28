//! # Walk::Found: what one walk returned
//!
//! ## Contract
//!
//! - `Struct`: the kept `Paths`, the count of reached entries `Scanned` and the
//!   walk's `Elapsed` time.
//! - `MUST` count every entry the walk reached in `Scanned`, including the ones
//!   the visitor refused (mechanism: `Walk::Fn::Fn` increments the counter for
//!   every entry).
//! - `MUST` hold `Paths` sorted and de-duplicated (mechanism: `Walk::Fn::Fn`
//!   sorts and dedups before it builds the value).
//!
//! ## Limits
//!
//! - Does not record the refused paths or why the visitor refused them.
//! - Does not guarantee that `Scanned` equals the number of paths kept.

/// One finished walk.
pub struct Struct {

	/// The paths the visitor kept, sorted and de-duplicated.
	pub Paths:Vec<PathBuf>,

	/// How many entries the walk reached.
	pub Scanned:usize,

	/// How long the walk took.
	pub Elapsed:Duration,
}

use std::{path::PathBuf, time::Duration};
