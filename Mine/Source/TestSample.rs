//! # Mine::TestSample: whether a motif sample is a test path
//!
//! ## Contract
//!
//! - `Fn(<Sample>) -> bool`: true when the sample path is a test path (`/test/`
//!   anywhere or a leading `test/`).
//! - `MUST` match only the two test path shapes (mechanism: `contains`/
//!   `starts_with`).
//!
//! ## Limits
//!
//! - Case-sensitive; a `Test/` path is not recognised.
//! - Does not check whether the file exists.

/// Whether a motif's sample comes from a test path: test fixtures call the
/// same names but rank after production declaration surfaces.
pub fn Fn(Sample: &str) -> bool {

	Sample.contains("/test/") || Sample.starts_with("test/")
}
