//! # Console::Dispatch::Reduce::Cascade: run reducers to fixed point in dependency order derived from the Reducer graph
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `cascade`
//!   Console command: run reducers to fixed point in dependency order derived
//!   from the Reducer graph.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Run reducers to fixed point in dependency order derived from the Reducer
/// graph.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	println!(
		"order: {}",
		Store::Flow::Cascade::Run::Order::Fn(&Path)?.join(" -> ")
	);

	let Steps = Store::Flow::Cascade::Run::Fn(&Path)?;

	if Steps.is_empty() {
		println!("cascade: at fixed point (no new reductions)");
	} else {
		println!("cascade: {} step(s)", Steps.len());

		for Each in Steps {
			println!("  {}", Each);
		}
	}

	Ok(())
}

use std::path::Path;
