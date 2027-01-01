//! # Console::Dispatch::Graph::Subscriptions: Subscription rows
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the
//!   `subscriptions` Console command: Subscription rows.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Subscription rows.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	for Each in Store::Projection::Subscription::Read(&Path)? {
		println!(
			"{:<24} {:<32} {:<12} {}",
			Each.ID, Each.Rail, Each.Consumer, Each.Detail
		);
	}

	Ok(())
}

use std::path::Path;
