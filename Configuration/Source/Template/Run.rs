//! # Template::Run: feed every Element's template, project the index, save it
//!
//! ## Contract
//!
//! - `Fn::Fn(<LandRoot>, <DryRun>, <Out>) -> Type<bool>`: feeds each Element in
//!   `Registry::Names` a `Model::Struct`, renders its card, composes the index
//!   through `Index::Fn::Fn`, projects the canonical `.npmrc` through
//!   `NPMrc::Write::Fn` and the shared `.cargo/config.toml` block through
//!   `CargoConfig::Project::Write::Fn` onto the Land root and every Element
//!   repo, writes each when the bytes differ and returns whether anything
//!   changed.
//! - `MUST` build cards only for Elements in `Registry::Names`; an Element with
//!   no exported template never gets an invented card (mechanism: loop over
//!   `Registry::Names`).
//! - Refuses a write when the rendered text equals the existing bytes: the
//!   `(DryRun, Changed)` match skips `Runtime::Project::Fn` and reports
//!   `Skipped` (mechanism: `match`).
//! - Refuses a write under `DryRun`: the flag returns before
//!   `Runtime::Project::Fn` (mechanism: `match`).
//! - `MUST` evaluate every folded projection even when the index or an earlier
//!   projection changed; one write run refreshes every stale artefact
//!   (mechanism: unconditional sequential accumulation, no short-circuit).
//!
//! ## Limits
//!
//! - Does not update a card for an Element without an exported template.
//! - Does not preserve formatting outside the rendered text; the whole target
//!   file is replaced when it changes.
//! - Does not create the Land root; `Runtime::Project::Fn` is given the
//!   resolved target path.
//!
//! Schema index: `Run` declares its two constants and its `Fn` leaf.

pub mod Fn;

pub mod IndexFile;

pub mod Repository;
