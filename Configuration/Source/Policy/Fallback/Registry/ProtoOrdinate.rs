//! # Policy::Fallback::Registry::ProtoOrdinate: the default protocol package
//!
//! ## Contract
//!
//! - `Const`: `"@codeeditorland/land"`, the default for
//!   `registry.protoOrdinate`: the workspace package that names the protocol
//!   Land targets.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// The workspace package that names the protocol Land targets.
pub const Const: &str = "@codeeditorland/land";
