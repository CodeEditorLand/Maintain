//! # Derive::Implementation::Path::Rest::RestCommands: The legacy logical key for the Rest command fact.
//!
//! ## Contract
//!
//! - `Const`: the legacy logical key for the Rest command fact; the path string
//!   names the typed `Store::Contract::Command` rows in `Target/Knowledge.redb`,
//!   not a file. `Derive::Implementation::Read::JSON` resolves it to those
//!   rows.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Path::Rest`; the parent module owns
//!   the shared contract.

/// The legacy logical key for the Rest command fact rows in
/// `Target/Knowledge.redb`; not a file.
pub(crate) const Const:&str = "Element/Rest/Generated/Fact/commands.json";
