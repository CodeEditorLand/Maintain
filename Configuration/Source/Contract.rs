//! # Contract: one generated cross-language Rust<->TypeScript contract owner
//!
//! ## Contract
//!
//! - `Facts::Types()` is the one authored schema/IDL for the stringly-typed
//!   contracts that are not Common DTO families: the status bar entry payload
//!   and ext-host `StatusBarItemDto`, the SCM raw-resource tuple/group shapes
//!   and bridge payload, and the Storage/Memento DTOs. It lives in typed Rust,
//!   not an internal JSON file.
//! - `Render` emits two typed projections from that schema:
//!   `Element/Sky/Source/Generated/Contract/CrossLanguage.ts` (interfaces plus
//!   strict runtime `encode`/`decode` codecs) and
//!   `Element/Common/Configuration/Source/Generated/Contract/CrossLanguage.rs`
//!   (serde DTOs with camelCase wire names, snake_case fields, aliases and a
//!   round-trip test module), plus the checked-in `Land.Certificate/1`
//!   certificate.
//! - `Derive::Domain` implements `Hosted::Derivation::Domain` with `ID =
//!   "Maintain.Contract.CrossLanguage"` and `VERSION = "cross-language/1"`. Its
//!   fingerprint folds the canonical schema digest and every pinned
//!   authoritative source; `Facts::Check_Pins` re-checks upstream TypeScript
//!   declarations, Mountain emitted payload keys and Common Rust DTO structs on
//!   every derive.
//! - `Gate::Check` is the read-only `ContractCheck` gate: fresh derive,
//!   computed invariants, error findings and byte comparison of all three
//!   artifacts. `Machine::Emit::<Derive::Domain>` (CLI `Maintain Contract`) is
//!   the only write path.
//!
//! ## Limits
//!
//! - The generated artifacts are not yet imported by Sky/Mountain consumers;
//!   the migration list (which hand mirrors they replace and which files are
//!   deleted once adopted) lives in
//!   `.notes/build-matrix/inspections/rust-ts-contract-generation.md`.
//! - `json` slots are opaque `serde_json::Value` / `JsonValue`; the shared URI
//!   codec owns their inner shape.
//! - Bump `Render::Domain_Version` when the renderer or schema semantics change
//!   the emitted bytes.

pub mod Derive;

pub mod Facts;

pub mod Gate;

pub mod Model;

pub mod Render;

#[cfg(test)]
mod Tests;
