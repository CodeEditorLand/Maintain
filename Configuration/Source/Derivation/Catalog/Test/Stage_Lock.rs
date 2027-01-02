//! # Derivation::Catalog::Test::Stage_Lock: serial lock for stage-cache tests
//!
//! ## Contract
//!
//! - `STAGE_LOCK`: serializes tests that install the global stage sink and inspect captured records.
//!
//! ## Limits
//!
//! - Test-only static.

pub(super) static STAGE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
