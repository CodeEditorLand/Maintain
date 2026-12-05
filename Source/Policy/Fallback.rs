
//! # Policy::Fallback: the values Land assumes when the policy is silent
//!
//! ## What this is
//!
//! One file per default: the format version, the default mode, the scope
//! roots and exclusions, the Cargo and npm write rules, the Python manager,
//! the verification command and deadline, the registry chain defaults, and
//! the lookup used outside the chain.
//!
//! ## Why it exists
//!
//! `Policy.json` is allowed to be partial. Every key it omits must still
//! resolve to the value Land has always behaved with, so a short file and a
//! long file produce the same pass. These constants are that baseline: the
//! loader merges the file over them and nothing else supplies a fallback.
//!
//! ## What it refuses
//!
//! - A second default site: a verb that writes `12` or `"latest"` itself has
//!   moved a default out of this family.
//! - A value the policy file decides: an empty list at the merge site means
//!   "the file names the entries", not "the entries are empty by policy".
//! - A dependency version: nothing here names a crate or package version,
//!   because a version is a decision and never a default.
//!
//! Schema index: `Fallback` declares the defaults the policy loader reads.

pub mod Concurrency;

pub mod DepGroups;

pub mod Exclude;

pub mod ExpandVersions;

pub mod IgnoreRustVersion;

pub mod Incompatible;

pub mod Lookup;

pub mod Manager;

pub mod Mode;

pub mod PinStyle;

pub mod ProtoOrdinate;

pub mod Providers;

pub mod Roots;

pub mod Target;

pub mod VerifyCommand;

pub mod VerifyTimeout;

pub mod Version;
