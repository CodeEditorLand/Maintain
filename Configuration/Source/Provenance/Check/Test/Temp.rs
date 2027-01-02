//! # Provenance::Check::Test::Temp: one temporary provenance test root cleaned on drop
//!
//! ## Contract
//!
//! - `Struct`: one temporary root directory under the OS temp directory.
//! - `Create`: create the root with a unique `<label>-<pid>-<counter>` name.
//! - `ImplDrop`: remove the root when the fixture drops.
//!
//! ## Limits
//!
//! - Writes and removes one directory under the OS temp directory.

pub(super) struct Struct {
	pub(super) Root: std::path::PathBuf,
}

impl Struct {
	/// Create a unique temporary root for one test label.
	pub(super) fn Create(Label: &str) -> Self {
		static NEXT: std::sync::atomic::AtomicUsize =
			std::sync::atomic::AtomicUsize::new(0);

		let Root = std::env::temp_dir().join(format!(
			"land-provenance-context-{Label}-{}-{}",
			std::process::id(),
			NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("create temporary root");

		Self { Root }
	}
}

pub mod ImplDrop;
