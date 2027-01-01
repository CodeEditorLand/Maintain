//! # Template::TsconfigCheck: the one Topcoat view for every `tsconfig.check.json`
//!
//! ## Contract
//!
//! - `MUST` read the shared JSON source from
//!   `TsconfigCheck/Source.json.template` through `include_str!`; this module
//!   only substitutes the per-Element variables, validates the JSON and renders
//!   (mechanism: `include_str!` + `serde_json`).
//! - `Model::TsconfigCheckModelRow`: the variables one Element contributes:
//!   `RootDir`, `Include`, `Declaration`, `EmitDeclarationOnly`, `Types` and
//!   `TypeRoots`.
//! - `Text::Fn(<Name>, <Model>) -> Result<String, String>`: substitutes the
//!   variables into the shared source, parses the result with `serde_json` and
//!   renders it through `Template::Render::Fn`.
//! - `Write::Fn(<LandRoot>, <DryRun>) -> Result<bool, String>`: projects the
//!   rendered config onto every existing
//!   `<LandRoot>/Element/<Name>/tsconfig.check.json` that has a `Model`.
//! - `MUST NOT` embed the JSON layout in this file: the source lives in
//!   `TsconfigCheck/Source.json` (mechanism: `include_str!` only).
//!
//! ## Limits
//!
//! - Only the five Elements with a `tsconfig.check.json` model are projected.
//! - Normalizes key order and formatting to the shared source; per-Element
//!   decisions are limited to the `Model` fields.
//!
//! Schema index: `TsconfigCheck` declares its six leaves.

pub mod Model;

pub mod Models;

pub mod Source;

pub mod Template;

pub mod Text;

pub mod Write;
