//! # Codegen::Sync: the IPC registry mirrors, rendered from derived facts
//!
//! ## Contract
//!
//! - `Schema index`: declares the artefact categories `Registry` (channel,
//!   event and route mirrors) and `Vocabulary` (define, handler and discard
//!   mirrors), the shared helpers `Mirror`, `Read`, `Relative` and `Walk`, the
//!   `Artefact` shape and the one entry point `Run`; owns no generator itself.
//! - `Artefact`: one rendered file before the write decision, its `Path` and
//!   `Text`.
//! - `MUST` every fact come from a `Derive` module and every TypeScript render
//!   pass go through `Generator::Codegen::Engine::Table` or the TypeScript
//!   `Syntactic::TypeScript::Machine`; this context renders and writes only
//!   (mechanism: each child calls its `Derive` owner).
//! - `MUST` the entry point stay `Run::Fn`; a new artefact is a new module plus
//!   one call there (mechanism: `Run` is the only public orchestrator).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Run` owns the dry-run and write
//!   decision and each artefact child owns its scan-to-text pass.
//! - Does not choose consumer destinations; each child names the path it writes
//!   so the migration to consumer-local projections can move one at a time.
//!
//! Because: the nine mirrors share one operation (`Maintain Codegen Sync`)
//! and one producer stamp, and the legacy verb must stay a thin renderer over
//! typed facts until the per-artefact verbs and consumer-local destinations
//! land.
//!
//! Schema index: `Sync` declares the artefact categories and their entry
//! point.

pub mod Artefact;

pub mod Mirror;

pub mod Read;

pub mod Registry;

pub mod Relative;

pub mod Run;

pub mod Vocabulary;

pub mod Walk;
