//! # Policy::Fallback: the values Land assumes when the policy is silent
//!
//! ## Contract
//!
//! - Each child owns one default constant the policy loader reads.
//! - `MUST` be the one site for every default `Policy.json` may omit: the
//!   loader merges the file over these values and nothing else supplies a
//!   fallback.
//! - `MUST NOT` name a dependency version: a version is a decision, never a
//!   default.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one constant.
//! - A list-valued default is not a policy decision; an empty list in
//!   `Policy::Load::Base` means the file names the entries.
//!
//! Schema index: `Fallback` declares the defaults the policy loader reads.

pub mod Concurrency;

pub mod DepGroup;

pub mod Exclude;

pub mod ExpandVersion;

pub mod IgnoreRustVersion;

pub mod Incompatible;

pub mod Lookup;

pub mod Manager;

pub mod Mode;

pub mod PinStyle;

pub mod ProtoOrdinate;

pub mod Provider;

pub mod Root;

pub mod Target;

pub mod VerifyCommand;

pub mod VerifyTimeout;

pub mod Version;
