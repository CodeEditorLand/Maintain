//! # Codegen::Generator::Services::Registry: the typed service registry rows and renderers
//!
//! ## Contract
//!
//! - `Row`: one typed registry row projected from a `CelServicesProbe` bag key.
//! - `Rows::Fn(Manifest) -> Result<Vec<Row>, String>`: project every bag key to
//!   one unique Rust identifier and its Rest fact identity; refuse duplicate
//!   keys, invalid identifiers and identifier collisions.
//! - `RenderRust::Fn(Rows) -> String`: render the Common Rust registry
//!   (`ServiceIdentifier` enum, `Registry` table, `Lookup`).
//! - `RenderTypeScript::Fn(Rows) -> String`: render the compact Sky TypeScript
//!   registry (`CelServiceKey`, `CelServiceKeyName`, `ReadCelService`) that
//!   startup consumers import.
//! - `RenderTypeScript::Table(Rows) -> String`: render the lazy Sky TypeScript
//!   service row table (`CelServiceEntry`, `CelServiceRegistry`,
//!   `LookupCelService`) importing the compact keys from the registry.
//!
//! ## Limits
//!
//! - Owns no key list: rows come only from the authored Services manifest that
//!   `Check::Validate` already resolves against the Rest facts.

pub mod Row;

pub mod Rows;

pub mod RenderRust;

pub mod RenderTypeScript;
