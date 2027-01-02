//! # DeriveImplementation::Implementation::Path::Rest::RestSurfaces: The legacy logical key for the Rest surface fact.
//!
//! ## Contract
//!
//! - `Const`: the legacy logical key for the Rest surface fact; the path string
//!   names the typed `Store::Inventory::Surface` rows in
//!   `Target/Knowledge.redb`, not a file. `Generator::Fact::Read::Fn` reads
//!   those rows from the store.
//!
//! ## Limits
//!
//! - One leaf of `DeriveImplementation::Implementation::Path::Rest`; the parent
//!   module owns the shared contract.

/// The legacy logical key for the Rest surface fact rows in
/// `Target/Knowledge.redb`; not a file.
pub const Const: &str = "Element/Rest/Generated/Fact/surfaces.json";
