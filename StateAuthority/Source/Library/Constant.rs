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

pub mod Identity;

pub mod Inputs;

pub(crate) mod Source;

use crate::Constant::Inputs::Const as Inputs;
