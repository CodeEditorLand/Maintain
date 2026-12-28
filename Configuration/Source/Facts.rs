//! # Facts: freshness, auto-regeneration and provenance of Rest's generated fact tree
//!
//! ## Contract
//!
//! - `Check`: read-only freshness report over the typed
//!   `Store::Upstream::FactSnapshot` row in `Target/Knowledge.redb` (schema,
//!   upstream identity and side-pass input digests) and over the scanned rows
//!   published as typed tables in the same store (per-row `SourceSHA256`
//!   against the current upstream source and the sealed store-table digests).
//! - `Ensure`: `Auto` verifies and, when stale, runs the existing Rest
//!   generator (`Rest.exe Fact`, cwd `Element/Rest`) under a lock and
//!   re-verifies; `Check` never writes and fails with the exact regeneration
//!   instruction; `Off` skips. `LAND_FACTS_MODE=auto|check|off` overrides the
//!   default and `LAND_REST_BIN` names the Rest binary.
//! - `Prelude`: the `Hosted::Derivation::Prelude` implementation installed on
//!   the shared derivation machine; it calls `Ensure::Auto` before every domain
//!   fingerprint, so refreshed fact bytes enter the derivation key.
//! - `Read_Only`: the thread-local guard check-mode entry points enter so a
//!   prelude inside a `--Check`/validate path never regenerates facts.
//! - `Rest`: locate and run the existing Rest binary; never runs cargo.
//! - `Proactor` (behind the `Reactor` Cargo feature): a single-owner completion
//!   proactor around `Ensure` — typed commands, single-flight per manifest
//!   digest, bounded in-flight permits, total timeout, cooperative cancellation
//!   of `Rest Fact`, stale-generation rejection, bounded outcome ledger and
//!   `Latest<Arc<Snapshot>>` observation.
//!
//! ## Limits
//!
//! - Auto-regeneration needs a built Rest binary; when it is absent the call
//!   fails with the exact build and regeneration instructions instead of
//!   building anything itself.
//! - The shallow check covers the `services`, `commands`, `channels`,
//!   `conditions` and `proxies` store rows; `schemas` (the large table) is only
//!   row-checked by the deep check used by the `facts` validator.

pub mod Check;

pub mod Ensure;

pub mod Prelude;

#[cfg(feature = "Reactor")]
pub mod Proactor;

pub mod Read_Only;

pub mod Rest;

/// Staged fact directory relative to the Land root (side-pass metadata; also
/// the synthetic test fixture root).
pub const Directory:&str = "Element/Rest/Generated/Fact";

/// Upstream source root relative to the Land root.
pub const Upstream_Root:&str = "Dependency/Microsoft/Dependency/Editor";

/// Upstream TypeScript source root relative to the Land root.
pub const Source_Root:&str = "Dependency/Microsoft/Dependency/Editor/src";

/// Store-backed fact tables whose rows carry `Module` + `SourceSHA256`,
/// shallow check.
pub const Source_Tables:&[&str] =
	&["services", "commands", "channels", "conditions", "proxies"];

/// Store-backed fact table checked only by the deep check (large table).
pub const Deep_Tables:&[&str] = &["schemas"];

/// The exact command to regenerate facts with the existing Rest generator.
pub fn Regen_Instruction() -> String {
	String::from(
		"cargo build -p Rest --bin Rest; then run `Maintain Facts` (or \
		 `Rest.exe Fact` with working directory Element/Rest)",
	)
}
