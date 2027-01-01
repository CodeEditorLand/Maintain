//! # Gate::Check::State: State category router
//!
//! ## Contract
//!
//! - Declares the `State` categories `DTO` (the public DTO parity gate),
//!   `Pulse` (watch spans and rings), `Checks` (digests, declarations, cfg,
//!   providers, reports, manifests and connective folds); each category router
//!   declares its children from `State/<Child>.rs`.
//! - Public re-export contract: `pub use DTO::*;` preserves every old path
//!   `State::<Child>`.
//! - Restricted re-export contract: `pub(in crate::Gate) use Pulse::*;`,
//!   `pub(in crate::Gate) use Checks::*;` preserve every old path
//!   `State::<Child>` at the original visibility inside `crate::Gate`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod DTO;

mod Pulse;

mod Checks;

pub use DTO::*;

pub(in crate::Gate) use Pulse::*;

pub(in crate::Gate) use Checks::*;
