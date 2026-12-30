//! # DeriveDTO::DTO: the Common DTO family and Mountain classification models
//!
//! ## Contract
//!
//! - `Read_Families(<LandRoot>) -> Result<Family_Manifest, String>`: build the
//!   Common family manifest from the typed `Manifest::Family::Const` table
//!   (schema `1`, families with a source file, non-empty unique `Structs` and
//!   the Sky/Mountain output paths).
//! - `Read_Classification(<LandRoot>) -> Result<Classification, String>`: build
//!   the Mountain classification manifest from the typed `Mapped`, `Pending`
//!   and `Allow` tables (schema `1`).
//! - `Fn(<LandRoot>) -> Result<Project, String>`: derive every Common DTO item
//!   from the family source trees, resolve each manifest `Structs` name to its
//!   declared item (including nested modules and the wire enum the
//!   `DefineTargets!` macro expands), and return the typed family model.
//! - `Common_Target(<Project>, <Family::DTO::Path>) -> Result<&Item_Model,
//!   String>`: resolve one Mapped target to its Common item.
//! - `Mountain_Item(<LandRoot>, <Path>, <Struct>) -> Result<Mountain_Item,
//!   String>`: read one mapped Mountain serde type and return its Rust and wire
//!   field/variant names.
//! - `Mountain_Sites(<LandRoot>) -> Vec<(String, String)>`: scan every serde
//!   derive site under `Element/Mountain/Configuration/Source`.
//! - `MUST` derive the field names from the Rust source, never from a second
//!   list (mechanism: `syn` over the manifest's family sources).
//! - Refuses a manifest name that resolves to no item, an ambiguous name, a
//!   duplicate TS name and an unreadable source (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Parses the family sources with `syn`; macro-generated items are read only
//!   for the `DefineTargets!` wire table, not arbitrary macros.
//! - `#[cfg(test)]` modules are skipped; a type that only exists in a test
//!   module is not a DTO.
//! - A type path that names no known item maps to `unknown` in the generated
//!   TypeScript instead of failing the generator; the parity gate checks the
//!   Mapped targets.
//!
//! Because: the Common family manifest names the DTOs, the Rust source owns
//! their fields, and one derivation feeds the Sky declarations, the Mountain
//! aliases and the parity gate.

#[path = "DTO/Contract.rs"]
pub mod Contract;

#[path = "DTO/Derive.rs"]
pub mod Derive;

#[path = "DTO/Manifest.rs"]
pub mod Manifest;

#[path = "DTO/Model.rs"]
pub mod Model;

#[path = "DTO/Parse.rs"]
pub mod Parse;

#[path = "DTO/Raw.rs"]
pub mod Raw;

#[path = "DTO/Resolve.rs"]
pub mod Resolve;

#[path = "DTO/Wire.rs"]
pub mod Wire;
