//! # LanguageAssociations: derived VS Code language-association tables
//!
//! ## Contract
//!
//! - `Facts`: reads the canonical Rest contribution fact
//!   (`Target/Knowledge.redb`) and the authored supplemental manifest
//!   (`Element/Mountain/Configuration/LanguageAssociations.json`); never
//!   re-scans upstream `package.json` manifests.
//! - `Model`: typed association tables - lowercased extension suffixes, exact
//!   filenames, filename glob patterns, lowercased aliases and the built-in
//!   language-id baseline.
//! - `Compute`: pure normalization over the typed fact rows. Built-in rows keep
//!   the fact's canonical order (extension id ascending, manifest language
//!   order, sorted association lists); supplemental languages are appended;
//!   equal-length/duplicate ties resolve to the last row in that order,
//!   mirroring VS Code's "last registered association wins" rule. A fact row
//!   without the `Filenames`/`FilenamePatterns` keys is refused as incomplete
//!   with the `Rest Fact` regeneration instruction.
//! - `Render`: deterministic Rust projection
//!   (`Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.rs`)
//!   plus its canonical `Land.Certificate/1` certificate.
//! - `Derive::Domain`: the `Hosted::Derivation::Domain` adapter
//!   (`Maintain.LanguageAssociations`, version `language-associations/1`),
//!   callable through `Hosted::Derivation::Machine::{Derive,Emit,Check}` and
//!   the derivation catalog.
//! - `Gate`: freshness and invariant check consumed by `Maintain Gate` and
//!   `Maintain LanguageAssociations --Check`.
//!
//! ## Limits
//!
//! - Path associations only: `firstLine` content detection, user-configured
//!   `files.associations` and runtime extension registration outside the
//!   scanned snapshot are not evaluated here.
//! - The generated tables are a typed projection for Mountain's resolver; the
//!   derivation itself never parses the generated Rust file back.
//!
//! `Model`, `Compute` and `Facts` live in the lower `LanguageAssociations` leaf
//! crate (`::LanguageAssociations::{Model, Compute, Facts}`); this module keeps
//! the domain adapters (`Derive`, `Gate`, `Render`, `Tests`).
//!
//! Because: Mountain's built-in extension/filename tables, syntax-highlighting
//! aliases and language-id baseline were hand-checked-in copies of VS Code
//! manifest data; one derived projection keeps them aligned with the Rest
//! contribution fact and the vendored manifests.

pub mod Derive;

pub mod Gate;

pub mod Render;

#[cfg(test)]
mod Tests;
