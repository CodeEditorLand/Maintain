//! # Policy::Fallback::Version: the default policy format version
//!
//! ## Contract
//!
//! - `Const`: `1`, the default for `version`: the policy format version this
//!   build understands.
//! - `MUST` be the one default for that key: `Policy::Load::Base` reads it when
//!   `Policy.json` omits the key.
//! - `MUST` be the version `Policy::Schema::Pin` writes into the schema as the
//!   `version` constant (mechanism: `Policy::Schema::Text`).
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: `Policy.json` is allowed to be partial, so an omitted key must
//! still resolve to the value Land has always used.

/// The policy format version this build understands.
pub const Const:u32 = 1;
