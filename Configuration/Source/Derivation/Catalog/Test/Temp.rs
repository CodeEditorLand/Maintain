//! # Derivation::Catalog::Test::Temp: isolated temporary target root for stage-cache tests
//!
//! ## Contract
//!
//! - `Struct::Create(Label)` creates a fresh temp directory with `Target`, and `Drop` removes it.
//!
//! ## Limits
//!
//! - Test-only fixture; writes under the OS temp directory only.

pub(super) struct Struct {
	pub(super) Root: PathBuf,
}

impl Struct {
	pub(super) fn Create(Label: &str) -> Self {
		static NEXT: AtomicUsize = AtomicUsize::new(0);

		let Root = std::env::temp_dir().join(format!(
			"land-derivation-stage-cache-{Label}-{}-{}",
			std::process::id(),
			NEXT.fetch_add(1, Ordering::Relaxed)
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(Root.join("Target")).expect("temp target");

		Struct { Root }
	}
}

impl Drop for Struct {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

use std::path::PathBuf;

use std::sync::atomic::{AtomicUsize, Ordering};
