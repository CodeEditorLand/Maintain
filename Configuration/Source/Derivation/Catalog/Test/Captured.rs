//! # Derivation::Catalog::Test::Captured: captured stage records for cache tests
//!
//! ## Contract
//!
//! - `CAPTURED`: records every stage event emitted while a test sink is installed.
//!
//! ## Limits
//!
//! - Test-only static.

pub(super) static CAPTURED: std::sync::Mutex<Vec<Hosted::Stage::Record>> = std::sync::Mutex::new(Vec::new());
