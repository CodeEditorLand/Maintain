//! # Fixture: the store fixture and the environment it lives in
//!
//! ## Contract
//!
//! - Declares `Environment`: the checks that prove the store fixture's
//!   environment - determinism, provenance, source digests, poison detection
//!   and the test-fixture exclusion.
//! - `MUST NOT` hold a fixture generator here; `Environment` reads the store
//!   the ingestion produced.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Environment` owns the checks.

pub mod Environment;
