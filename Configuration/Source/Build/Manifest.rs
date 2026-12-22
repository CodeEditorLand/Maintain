//! # Build::Manifest: the `[package]` section a build reads
//!
//! ## Contract
//!
//! - `Struct`: deserialises the `[package]` section of a `Cargo.toml`.
//! - `Struct::Version(&self) -> &str`: the version the manifest states.
//! - `MUST` the serde keys stay `package` and `version`.
//! - Refuses a manifest missing `package.version` when deserialisation fails
//!   (mechanism: serde `Deserialize`).
//!
//! ## Limits
//!
//! - Reads only the version; ignores every other manifest field.
//!
//! Implementation detail: `Meta` is the nested `[package]` table this
//! struct deserialises and is read by `Struct` alone.

use serde::Deserialize;

/// The `[package]` section of a `Cargo.toml`.
#[derive(Deserialize, Debug)]
pub struct Struct {

	/// The metadata within the `package` section.
	#[serde(rename = "package")]
	Package:Meta,
}

impl Struct {

	/// The version the manifest states.
	pub fn Version(&self) -> &str { &self.Package.Version }
}

/// The metadata within the `package` section.
#[derive(Deserialize, Debug)]
struct Meta {

	/// The version string of the package.
	#[serde(rename = "version")]
	Version:String,
}
