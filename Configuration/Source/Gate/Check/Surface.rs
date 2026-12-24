//! # Gate::Check::Surface: Surface category router
//!
//! ## Contract
//!
//! - Declares the `Surface` categories `Checks` (the public effect-claims,
//!   track-model and services-parity checks), `Internal` (the restricted
//!   generated-source, gate-file, water, codegen, fixture and factory
//!   checks); each category router declares its children from
//!   `Surface/<Child>.rs`.
//! - Public re-export contract: `pub use Checks::*;` preserves every old
//!   path `Surface::<Child>`.
//! - Restricted re-export contract: `pub(in crate::Gate) use Internal::*;`
//!   preserves every old path `Surface::<Child>` at the original visibility
//!   inside `crate::Gate`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod Checks;

mod Internal;

pub use Checks::*;

pub(in crate::Gate) use Internal::*;
