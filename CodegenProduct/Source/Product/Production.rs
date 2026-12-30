//! # CodegenProduct::Product::Production: whether this run is a release
//!
//! ## Contract
//!
//! - `Fn() -> bool`: answer whether this run is a production build through
//!   `Compositional::Environment::Root::Is_Production::Fn`.
//! - `MUST` be the one place callers ask the production question (mechanism:
//!   environment merge and script capture call this function).
//!
//! ## Limits
//!
//! - Does not read the environment itself; `Compositional::Environment` owns
//!   the variable test.
//! - Does not distinguish an unset variable from an empty one beyond what
//!   `Is_Production` does.
//!
//! Because: the shell merge sourced a `.Production` sibling only for a
//! release, and one answer keeps the environment merge and script capture
//! from disagreeing about which files a release reads.

/// Whether the caller asked for a production build.
pub fn Fn() -> bool { Compositional::Environment::Root::Is_Production::Fn() }
