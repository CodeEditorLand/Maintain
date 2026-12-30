//! # Test::Gate::Generation: synthetic negative controls for the generation checks
//!
//! ## Contract
//!
//! - `Schema index`: declares `DuplicateRowIsRefused`, `MissingRowIsRefused`,
//!   `RetiredRowIsRefused`, `StaleRowIsRefused`, `CollidingOutputIsRefused`,
//!   `UnallowlistedSpliceIsRefused`, `BadProvenanceHeaderIsRefused`.
//! - Every child builds an explicit ledger view from the live typed ledger and
//!   mutates one field so the pure `Gate::Generation::At::*::Check` refuses the
//!   broken view, with a positive control proving the unmutated view passes.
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

#[path = "Generation/UnallowlistedSpliceIsRefused.rs"]
pub mod UnallowlistedSpliceIsRefused;

#[path = "Generation/BadProvenanceHeaderIsRefused.rs"]
pub mod BadProvenanceHeaderIsRefused;

#[path = "Generation/OutcomeCache.rs"]
pub mod OutcomeCache;

#[path = "Generation/BroadReadCache.rs"]
pub mod BroadReadCache;
