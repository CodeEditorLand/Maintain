//! # DeriveImplementation::Implementation::Path::Rest::RestServices: The legacy logical key for the Rest service fact.
//!
//! ## Contract
//!
//! - `Const`: the legacy logical key for the Rest service fact; the path string
//!   names the typed `Store::Contract::Service` rows in
//!   `Target/Knowledge.redb`, not a file. `Generator::Fact::Read::Fn` reads
//!   those rows from the store.
//!
//! ## Limits
//!
//! - One leaf of `DeriveImplementation::Implementation::Path::Rest`; the parent
//!   module owns the shared contract.

/// The legacy logical key for the Rest service fact rows in
/// `Target/Knowledge.redb`; not a file.
pub const Const: &str = "Element/Rest/Generated/Fact/services.json";
