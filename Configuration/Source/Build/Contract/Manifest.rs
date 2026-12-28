//! # Build::Contract::Manifest: the `[package]` section a build reads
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

/// The `[package]` section of a `Cargo.toml`.
#[derive(Deserialize, Debug)]
pub struct Struct {

	/// The metadata within the `package` section.
	#[serde(rename = "package")]
	Package:Meta::Struct,
}

pub mod Version;

mod Meta;

use serde::Deserialize;
