//! # Template::Tests: contract tests for the Element template registry, run and docs outcome
//!
//! ## Contract
//!
//! - `Registry`: `Names` is exactly the sorted Element directories that export
//!   `Source/Template.rs` or the legacy `Template.rs`, `Emoji` answers every
//!   registered name and no other, and `Render` renders one card per registered
//!   name and refuses an unknown name.
//! - `Run`: the index semantic input digest is stable and canonical, and the
//!   index-file and repository constants name the generated layout.
//! - `Docs`: the verification outcome passes exactly when it carries no failure
//!   and wraps as its canonical `ConfigurationOutcome` Container row.
//!
//! ## Limits
//!
//! - Reads the checkout's Element templates only; never writes the repository,
//!   its caches or the folded projections. `Profiles` and
//!   `EnvironmentLayerDescriptor` own their module-local tests.
//!
//! Schema index: `Tests` declares the `Docs`, `Registry` and `Run` test
//! categories.

pub mod Docs;

pub mod Registry;

pub mod Run;
