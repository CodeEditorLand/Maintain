//! # Derive::Diff: upstream's own realization selection
//!
//! ## What this is
//!
//! Reads the `linesDiffComputers` factory: the names of the selectable diff
//! backends and the form of the expression that produces each.
//!
//! ## Why it exists
//!
//! R16's finding is that the pattern Land wants already ships: four
//! realizations, one contract, an adapter and a verifier. Extracting the
//! factory turns that into evidence rather than aspiration.
//!
//! ## What it refuses
//!
//! - A qualification: selection is not verification.
//! - A behaviour: the record names backends, it does not describe them.
//!
//! Schema index: `Diff` declares its child modules.

pub mod Extract;

pub mod Project;
