
//! # Configuration::Environment::Inventory: the variables by layer
//!
//! ## What this is
//!
//! One map per layer that reads environment variables: build flags, build
//! configuration, Node, Rust, Mountain, Tauri, Apple signing, Android, CI,
//! API, and everything else.
//!
//! ## Why it exists
//!
//! The layers change independently, and a maintainer looking for a Node
//! variable should not read the Android block. Splitting by layer keeps each
//! one a named relation of the inventory.
//!
//! ## What it refuses
//!
//! - A merged map: a variable belongs to one layer.
//! - A derived key: every field pins the shipped spelling, including
//!   `build_flags` and `build_config`.
//! - A required layer: an absent block is `None`.

use std::collections::HashMap;

use serde::Deserialize;

/// The environment variables the build knows, by layer.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The build flag variables.
	#[serde(rename = "build_flags")]
	pub BuildFlags:Option<HashMap<String, super::Info::Struct>>,

	/// The build configuration variables.
	#[serde(rename = "build_config")]
	pub BuildConfig:Option<HashMap<String, super::Info::Struct>>,

	/// The Node.js variables.
	#[serde(rename = "node")]
	pub Node:Option<HashMap<String, super::Info::Struct>>,

	/// The Rust variables.
	#[serde(rename = "rust")]
	pub Rust:Option<HashMap<String, super::Info::Struct>>,

	/// The Mountain variables.
	#[serde(rename = "mountain")]
	pub Mountain:Option<HashMap<String, super::Info::Struct>>,

	/// The Tauri variables.
	#[serde(rename = "tauri")]
	pub Tauri:Option<HashMap<String, super::Info::Struct>>,

	/// The Apple signing variables.
	#[serde(rename = "apple")]
	pub Apple:Option<HashMap<String, super::Info::Struct>>,

	/// The Android variables.
	#[serde(rename = "android")]
	pub Android:Option<HashMap<String, super::Info::Struct>>,

	/// The CI variables.
	#[serde(rename = "ci")]
	pub CI:Option<HashMap<String, super::Info::Struct>>,

	/// The API variables.
	#[serde(rename = "api")]
	pub API:Option<HashMap<String, super::Info::Struct>>,

	/// The variables that belong to no other layer.
	#[serde(rename = "other")]
	pub Other:Option<HashMap<String, super::Info::Struct>>,
}
