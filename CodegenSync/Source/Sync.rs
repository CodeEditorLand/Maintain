//! # CodegenSync::Sync: the IPC registry mirrors, rendered from derived facts
//!
//! ## Contract
//!
//! - `Schema index`: declares the artefact categories `Registry` (channel,
//!   event, route and Rust carrier projections) and `Vocabulary` (define,
//!   handler, discard and wire-owner mirrors), the shared helpers `Mirror` and
//!   `Read`, the `Artefact` shape and the one entry point `Run`; owns no
//!   generator itself.
//! - `Artefact`: one rendered file before the write decision, its `Path` and
//!   `Text`.
//! - The `Registry::Carrier` child renders the twelve checked-in Rust carrier
//!   bodies (`Channel.rs`, `SkyEvent.rs`, `Priority.rs`, the seven
//!   `Channel/Route/*.rs` const arrays and the Mountain
//!   `CommandDescriptor/{FileRows,DomainRows}.rs` rows) from
//!   `Common::IPC::Descriptor::Table`, splicing only their marker-delimited
//!   generated rows and stamping the producer banner once; `Run` writes them
//!   verbatim (`Hosted::File::Writes::WriteChanged::Fn`) so every authored shell byte
//!   is kept unchanged.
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
//! Because: the mirrors and carrier projections share one operation (`Maintain
//! Codegen Sync`) and one producer stamp, and the legacy verb must stay a thin
//! renderer over typed facts until the per-artefact verbs and consumer-local
//! destinations land.
//!
//! Schema index: `Sync` declares the artefact categories and their entry
//! point.

pub mod Artefact;

pub mod Mirror;

pub mod Read;

pub mod Registry;

pub mod Run;

pub mod Vocabulary;
