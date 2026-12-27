//! # Build::Transaction::Mountain::Fact::Commands: emit `Generated/Rest/Commands.rs` from Rest's command fact
//!
//! ## Contract
//!
//! - `EmitCommands(Directives)`: reads `../Rest/Generated/Fact/commands.json`
//!   through `Fn`, renders the command registry through
//!   `Store::Build::Emit::Command_Registry::Fn` (every current command id,
//!   sorted and deduplicated by id + side) and writes
//!   `Generated/Rest/Commands.rs` through `Out` (provenance +
//!   write-if-changed).
//! - `MUST` derive from the fact tree, not from the optional legacy
//!   `Knowledge.redb` store, so every command id the current facts carry is
//!   emitted and a stale store cannot overwrite the table.
//! - `MUST` refuse a missing fact (`Require_Fact`) and a fact file that cannot
//!   be read or parsed.
//! - `MUST NOT` hand-write ids: the rows come from `commands.json` and the
//!   rendering from `Store::Build::Emit::Command_Registry`.
//!
//! ## Limits
//!
//! - It does not regenerate facts; `Facts::Ensure::Auto` runs before the
//!   Mountain pipeline stages so the fact file is current.
//! - Rows with an empty id are not commands and are dropped by the emitter.

pub mod EmitCommands;

pub mod Facts;

pub mod File;

pub mod Fn;

/// The provenance producer stamped on the settled registry file; matches the
/// `Constructive::Registry` producer so the facts-tree emit gate compares
/// byte-identical banners.
pub(crate) const Producer:&str = "Model from Knowledge.redb";
