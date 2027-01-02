//! # StateAuthority::Constant: identity tags, inputs and crate-relative source paths
//!
//! ## Contract
//!
//! - `Identity`: the matrix schema, domain id, version, generator, regeneration
//!   command and generated TypeScript artifact path.
//! - `Inputs::Const`: repository-relative inputs the matrix reads, fingerprints
//!   and hashes into `SourceDigests`.
//! - `Source`: crate-relative source path constants; internal to the crate.
//!
//! ## Limits
//!
//! - Constants only; no derivation logic.

#[path = "Constant/Identity.rs"]
pub mod Identity;

#[path = "Constant/Inputs.rs"]
pub mod Inputs;

#[path = "Constant/Source.rs"]
pub(crate) mod Source;
