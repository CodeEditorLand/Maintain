//! # GeneratorRegistry::Ledger: ledger schema tags, sections, finding rows, ledger rows and committed tables
//!
//! ## Contract
//!
//! - Declares the `Ledger` family leaves; consumers use path-qualified names
//!   such as `Module::Item::Fn` through the declared `pub mod` children.
//!
//! ## Limits
//!
//! - Barrel only: no items, no `pub use` re-exports.

pub mod Findings;

pub mod Generation;

pub mod Ledger_Finding;

pub mod Ledger_Row;

pub mod Overlaps;

pub mod Schema;

pub mod Section;
