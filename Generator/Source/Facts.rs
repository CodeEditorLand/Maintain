//! # Facts: freshness, auto-regeneration and the Rest Fact runner (shared leaf)
//!
//! ## Contract
//!
//! - `Check`: read-only freshness report over the typed
//!   `Store::Upstream::FactSnapshot` row and the scanned typed store tables
//!   (per-row `SourceSHA256` and sealed store-table digests).
//! - `Ensure`: `Auto`/`Auto_With_Runner` verify facts and, when stale, run the
//!   Rest Fact generator through a caller-supplied `Runner`; `Direct` runs the
//!   binary directly (the Mountain build-script path), while Maintain supplies
//!   a stage-cached runner wrapping `Rest::CLI::Run::Inspect::Fact::Stage`.
//! - `Rest`: locate and spawn `<binary> Fact` with working directory
//!   `Element/Rest`; it never invokes cargo or any build system.
//! - `Read_Only`: thread-local check-mode guard; while active `Ensure::Auto`
//!   behaves like `Check`.
//!
//! ## Limits
//!
//! - `Ensure` owns no stage-cache policy: the injected `Runner` owns how the
//!   Rest Fact child is probed and spawned.
//! - The Rest binary must be built from current sources; a stale binary is
//!   reported by the post-run freshness check.

pub mod Check;

pub mod Ensure;

pub mod Read_Only;

pub mod Rest;

/// Staged fact directory relative to the Land root (side-pass metadata; also
/// the synthetic test fixture root).
pub const Directory: &str = "Element/Rest/Generated/Fact";

/// Upstream TypeScript source root relative to the Land root.
pub const Source_Root: &str = "Dependency/Microsoft/Dependency/Editor/src";

/// Store-backed fact tables whose rows carry `Module` + `SourceSHA256`,
/// shallow check.
pub const Source_Tables: &[&str] =
	&["services", "commands", "channels", "conditions", "proxies"];

/// Store-backed fact table checked only by the deep check (large table).
pub const Deep_Tables: &[&str] = &["schemas"];

/// The policy for running the Rest Fact generator when facts are stale.
pub trait Runner {

	/// Run the generator (or report a cached hit) for `Root`.
	fn Run(&self, Root: &Path) -> Result<(), String>;

	/// Run the generator with a cooperative cancel flag.
	fn Run_Cancellable(
		&self,

		Root: &Path,

		Cancel: &AtomicBool,
	) -> Result<(), String> {
		let _ = Cancel;

		self.Run(Root)
	}
}

/// The direct runner: spawn the Rest binary without a stage-cache probe.
pub struct Direct;

impl Runner for Direct {

	fn Run(&self, Root: &Path) -> Result<(), String> { self::Rest::Run(Root) }

	fn Run_Cancellable(
		&self,

		Root: &Path,

		Cancel: &AtomicBool,
	) -> Result<(), String> {
		self::Rest::Run_Cancellable(Root, Cancel)
	}
}

use std::{path::Path, sync::atomic::AtomicBool};
