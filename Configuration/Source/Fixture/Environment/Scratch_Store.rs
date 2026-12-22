//! # LibraryMaintain::Fixture::Environment::Scratch_Store: copy the store into a scratch directory
//!
//! ## Contract
//!
//! - `Fn(<StorePath>, <Name>) -> Result<PathBuf, String>`: copies the store
//!   into a per-poison scratch directory as `Knowledge.redb` and returns the
//!   copy path.
//!
//! ## Limits
//!
//! - Does not remove the scratch directory; `With_Scratch` cleans it up.
//! - Removes any pre-existing directory with the same process id, name and
//!   serial.

use std::path::{Path, PathBuf};

/// Monotonic suffix so two poison rows (or two test threads) never share a
/// scratch directory.
static Scratch_Counter:std::sync::atomic::AtomicUsize =
	std::sync::atomic::AtomicUsize::new(0);

/// Copy the store into a scratch directory for one poison row.
pub fn Fn(StorePath:&Path, Name:&str) -> Result<PathBuf, String> {

	let Serial =
		Scratch_Counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

	let Dir = std::env::temp_dir().join(format!(
		"maintain-fixture-poison-{}-{Name}-{Serial}",

		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Dir);

	std::fs::create_dir_all(&Dir)
		.map_err(|Each| format!("scratch directory: {Each}"))?;

	let At = Dir.join("Knowledge.redb");

	std::fs::copy(StorePath, &At)
		.map_err(|Each| format!("store copy: {Each}"))?;

	Ok(At)
}
