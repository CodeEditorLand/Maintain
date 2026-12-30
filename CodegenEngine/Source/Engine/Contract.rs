//! # CodegenEngine::Engine::Contract: one upstream operation into one Plan
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: extract one pinned
//!   upstream operation, write its record and metadata into the Plan database,
//!   write the TypeScript projection through
//!   `Generator::Codegen::Engine::Emit::Write`, and return whether anything
//!   changed.
//! - `MUST` read the pinned client from `Source`, never search for it.
//! - `MUST` return `false` without rewriting the Plan or projections when the
//!   stored record, metadata and projections already match (mechanism:
//!   `Changed` comparison before the write arm).
//! - Refuses a dry run that writes anything: `DryRun` prints the outcome and
//!   returns before the database or file arms (mechanism: `match (DryRun,
//!   Changed)`).
//! - Refuses an extraction or identity failure (mechanism: `Enum::Refused`
//!   joining every reason the extractor collected).
//!
//! ## Limits
//!
//! - Does not publish a complete Plan; it publishes the one operation
//!   incrementally, so a caller replacing a whole selection must use
//!   `Database::Replace`.
//! - Does not rewrite unchanged files, but still records an Export receipt for
//!   the run.
//! - Does not verify the generated TypeScript beyond the shared write stage's
//!   tsrs gate.
//!
//! Because: this is the round trip the architecture exists to make routine:
//! source, derivation, identity, storage, projection.
//!
//! Implementation detail: `Source`, `Consumers`, `Places` and `Evidence` are
//! used by `Fn` alone.
//!
//! Schema index: `Contract` declares its children and owns no definition of
//! its own.

mod Constants;

mod Evidence;

pub mod Fn;

mod Places;

pub mod TypeScript;
