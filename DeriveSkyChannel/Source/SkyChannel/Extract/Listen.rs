//! # DeriveSkyChannel::SkyChannel::Extract::Listen: the TypeScript listener uses read from syntax.
//!
//! ## Contract
//!
//! - `TypeScript`: read every listener use in one TypeScript module.
//! - `TypeScriptExtractor`: the one selection pass over a parsed TypeScript
//!   module.
//! - `TypeScriptCollector`: the OXC visitor that collects listener uses.
//! - `CallName`: the identifier a call's callee names, when it names one.
//! - `FirstArgument`: the first argument as a string, when it is a string
//!   literal.
//!
//! ## Limits
//!
//! - Does not follow aliases or computed member access; an unknown
//!   `SkyEvent.<Variant>` yields no listener row rather than a guess.
//!
//! Because: the listener side is one OXC visitor over the same event table the
//! Rust emit scan uses.

#[path = "Listen/CallName.rs"]
pub mod CallName;

#[path = "Listen/FirstArgument.rs"]
pub mod FirstArgument;

#[path = "Listen/TypeScript.rs"]
pub mod TypeScript;

#[path = "Listen/TypeScriptCollector.rs"]
pub mod TypeScriptCollector;

#[path = "Listen/TypeScriptExtractor.rs"]
pub mod TypeScriptExtractor;
