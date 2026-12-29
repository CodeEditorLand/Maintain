//! # Derive::Implementation::Path::Rest::RestSchemas: The legacy logical key for the Rest schema fact.
//!
//! ## Contract
//!
//! - `Const`: the legacy logical key for the Rest schema fact; the path string
//!   names the typed `Store::Contract::Schema` rows in `Target/Knowledge.redb`,
//!   not a file. `Derive::Implementation::Read::JSON` resolves it to those
//!   rows.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Path::Rest`; the parent module owns
//!   the shared contract.

/// The legacy logical key for the Rest schema fact rows in
/// `Target/Knowledge.redb`; not a file.
pub(crate) const Const:&str = "Element/Rest/Generated/Fact/schemas.json";
