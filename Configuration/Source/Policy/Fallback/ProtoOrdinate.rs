//! # Policy::Fallback::ProtoOrdinate: the default protocol package
//!
//! ## Contract
//!
//! - `Const`: `"@codeeditorland/land"`, the default for
//!   `registry.protoOrdinate`: the workspace package that names the protocol
//!   Land targets.
//! - `MUST` be the one default for that key: `Policy::Load::Base` reads it when
//!   `Policy.json` omits the key.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: `Policy.json` is allowed to be partial, so an omitted key must
//! still resolve to the value Land has always used.

/// The workspace package that names the protocol Land targets.
pub const Const:&str = "@codeeditorland/land";
