//! # Test::Gate::Generation: synthetic negative controls for the generation checks
//!
//! ## Contract
//!
//! - `Schema index`: declares `DuplicateRowIsRefused`, `MissingRowIsRefused`,
//!   `RetiredRowIsRefused`, `StaleRowIsRefused`, `CollidingOutputIsRefused`,
//!   `OutcomeCache`, `BroadReadCache`.
//! - Every child builds an explicit ledger view (live or scratch) and mutates
//!   one field so the pure `Gate::Generation::At::*::Check` refuses the broken
//!   view, with a positive control proving the unmutated view passes;
//!   `OutcomeCache` and `BroadReadCache` cover the declared-input outcome cache
//!   for the retained generation, template and profile-matrix checks.
//!
//! ## Limits
//!
//! - Synthetic views only; they never regenerate artifacts, write files or run
//!   the live-tree `Gate::Fn` checks (those run through `Maintain Gate` and
//!   `Gate::Derivation`).

#[path = "Generation/DuplicateRowIsRefused.rs"]
pub mod DuplicateRowIsRefused;

#[path = "Generation/MissingRowIsRefused.rs"]
pub mod MissingRowIsRefused;

#[path = "Generation/RetiredRowIsRefused.rs"]
pub mod RetiredRowIsRefused;

#[path = "Generation/StaleRowIsRefused.rs"]
pub mod StaleRowIsRefused;

#[path = "Generation/CollidingOutputIsRefused.rs"]
pub mod CollidingOutputIsRefused;

#[path = "Generation/OutcomeCache.rs"]
pub mod OutcomeCache;

#[path = "Generation/BroadReadCache.rs"]
pub mod BroadReadCache;
