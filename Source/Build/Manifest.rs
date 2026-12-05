
//! # Build::Manifest: the `[package]` section a build reads
//!
//! ## What this is
//!
//! The `package` block of a `Cargo.toml`, reduced to the one field a build
//! needs: the version it copies into the Tauri configuration.
//!
//! ## Why it exists
//!
//! The Tauri configuration states a version, and the manifest states
//! another. The build reads the manifest's version once and writes it into
//! the configuration, so the two cannot disagree in a shipped artefact.
//!
//! ## What it refuses
//!
//! - A derived key: the block pins `package` and `version`.
//! - A second reader: only the orchestration deserialises this.
//! - A public field: the version is read through `Version`.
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
