//! # ServiceGraph::Derive: typed callable domain input
//!
//! ## Contract
//!
//! - `Input { Root: PathBuf, Options: Options::Struct }`: the typed input of
//!   the service-graph derivation domain.
//! - `Fn(Input) -> Result<Result::Struct, String>`: pure compute over the Land
//!   root and options; no file is written. A generic Deriver engine can wrap
//!   this function as a domain (fingerprint the root path plus the options
//!   fields, encode the typed result, and project `Report::JSON::Fn` into an
//!   optional JSON artifact).
//!
//! ## Limits
//!
//! - No engine-specific trait is referenced here; the shared
//!   `Hosted::Derivation` adapter can be layered on without changing this API.

/// Typed input of the service-graph derivation domain.
#[derive(Debug, Clone)]
pub struct Input {

	pub Root:std::path::PathBuf,

	pub Options:crate::ServiceGraph::Options::Struct,
}

/// Run the service-graph derivation over `Input` (pure compute, no writes).
///
/// # Errors
///
/// Returns an error when the facts or sources cannot be read or parsed.
pub fn Fn(Input:&Input) -> Result<crate::ServiceGraph::Result::Struct, String> {

	crate::ServiceGraph::Validate::Fn(&Input.Root, &Input.Options)
}
