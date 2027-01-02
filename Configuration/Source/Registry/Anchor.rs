//! # Registry::Anchor: VerificationMatrix anchor builders for registry rows
//!
//! ## Contract
//!
//! - `Test::Fn(Path, Name)`, `Unit_Control::Fn(Reference)` and
//!   `Vitest_Control::Fn(Reference)` build the typed VerificationMatrix
//!   unit-test and negative-control references embedded in `Derivation::Gates`
//!   and `Validators` rows.
//!
//! ## Limits
//!
//! - Builders only; each registry row owns which anchors it declares.

pub mod Test;

pub mod Unit_Control;

pub mod Vitest_Control;


