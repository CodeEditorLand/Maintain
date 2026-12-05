
//! # Configuration::Binary::Updater: the in-app updater settings
//!
//! ## What this is
//!
//! Whether the product updates itself, the endpoints it asks, and the public
//! key a release must be signed with.
//!
//! ## Why it exists
//!
//! An updater without a pinned public key accepts any release the endpoint
//! serves. Naming the key beside the endpoints makes that guarantee a
//! configuration decision a maintainer can read.
//!
//! ## What it refuses
//!
//! - An unpinned key: the field exists so the guarantee can be stated.
//! - A derived key: every field pins the shipped spelling.
//! - An implicit enable: `enabled` is a value the build reads.

use serde::Deserialize;

/// The in-app updater settings.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// Whether the product updates itself.
	#[serde(rename = "enabled")]
	pub Enabled:Option<bool>,

	/// The endpoints the updater asks for a release.
	#[serde(rename = "endpoints")]
	pub Endpoints:Option<Vec<String>>,

	/// The public key a release must be signed with.
	#[serde(rename = "pubkey")]
	pub Pubkey:Option<String>,
}
