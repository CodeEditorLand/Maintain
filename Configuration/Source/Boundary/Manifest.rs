//! # Boundary::Manifest: dependency manifests read for forbidden names
//!
//! ## Contract
//!
//! - Declares `Deps_Of`, `Forbidden_Package` and `Package_Deps_Of`.
//! - `Deps_Of::Fn(Manifest) -> Vec<String>`: forbidden dependency names declared
//!   in a Cargo manifest.
//! - `Package_Deps_Of::Fn(Manifest) -> Vec<String>`: forbidden package names
//!   declared in a `package.json` manifest.
//! - `Forbidden_Package::Fn(Name) -> bool`: whether a package name crosses the
//!   research/keys/Water boundary.
//!
//! ## Limits
//!
//! - An unparsable manifest yields an empty list; this is a scanner, not a
//!   manifest validator.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Deps_Of;

pub mod Forbidden_Package;

pub mod Package_Deps_Of;
