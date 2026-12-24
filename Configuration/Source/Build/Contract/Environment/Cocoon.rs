//! # Build::Contract::Environment::Cocoon: the tier-define variable
//!
//! ## Contract
//!
//! - `Const: &str = "CocoonTierDefine"`: the name of the variable carrying the
//!   JSON blob of `__LandTier_<Capability>__` replacement tokens.
//! - `MUST` the literal keep its shipped spelling; the argument parser and the
//!   child forwarding share it.
//!
//! ## Limits
//!
//! - Does not parse or validate the value; it is only the variable name.

/// The variable carrying the Cocoon tier defines.
pub const Const:&str = "CocoonTierDefine";
