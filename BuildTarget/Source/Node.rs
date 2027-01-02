//! # BuildTarget::Node: the Sidecar-vendored Node runtime a build selects
//!
//! ## Contract
//!
//! - `Executable::Fn`: the host Node binary under
//!   `Element/SideCar/<triple>/NODE/<version>`; the layout comes from
//!   `Hosted::Platform::Node::Executable`.
//! - `Installed::Fn`: the numeric majors provisioned with that binary,
//!   ascending; the scanner comes from `Hosted::Platform::Node::Installed`.
//! - `Resolve::Fn`: an explicit, non-empty version wins when provisioned; an
//!   absent or blank version selects the highest installed numeric major.
//! - `MUST` compare majors numerically, never lexicographically.
//! - Refuses a requested version that is not provisioned, naming the version
//!   and the expected executable; refuses when none is installed and none
//!   requested.
//!
//! ## Limits
//!
//! - Reads the SideCar directory tree, not `Cache.json`: a cache row is a
//!   target, not a downloaded runtime.
//! - Ignores a non-numeric major directory and a major directory without the
//!   host executable.
//!
//! The SideCar-vendored layout and version scanner are owned by
//! `Hosted::Platform::Node`; these leaves bind that scanner to the Land root's
//! `Element/SideCar/<triple>/NODE` directory and keep `Resolve`'s refusal text.

pub mod Executable;

pub mod Installed;

pub mod Resolve;
