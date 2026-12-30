//! # Query: the identity, derived through a tracked query graph
//!
//! ## Contract
//!
//! - Schema index: declares `Build`, `Demand`, `Exchange` and `Input`; owns no
//!   definition.
//! - `MUST NOT` hold a second kernel: every digest is taken by
//!   `Identity::Fingerprint` (mechanism: child queries call it).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Build` owns the tracked build
//!   key, `Demand` the upstream demand evaluation, `Exchange` the stdin/stdout
//!   request surface, `Input` the tracked identity record.
//! - Does not compile without the `Query` feature.
//!
//! Because: the identity kernel answers what a computation means while Salsa
//! answers when it must run again, and keeping them apart lets a test prove
//! both paths agree.

#[macro_use]
pub mod Lexeme;

pub mod Build;

pub mod Demand;

pub mod Exchange;

pub mod Input;

/// The Salsa setter trait callers need to change a tracked input.
pub use salsa::Setter;
