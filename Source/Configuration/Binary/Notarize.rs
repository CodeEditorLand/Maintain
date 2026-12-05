
//! # Configuration::Binary::Notarize: how the product is notarized
//!
//! ## What this is
//!
//! One block per platform that notarizes a product. macOS is the only one
//! today.
//!
//! ## Why it exists
//!
//! Notarization is a shipping step with its own credentials, and keeping it
//! separate from signing means a platform can sign without notarizing and
//! the difference is visible in the file.
//!
//! ## What it refuses
//!
//! - A merged signing block: the two steps use different material.
//! - A secret: the block names where the credentials come from.
//! - A derived key: the platform key is pinned.

use serde::Deserialize;

pub mod MacOS;

/// The notarization settings of each platform.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The macOS notarization settings.
	#[serde(rename = "macos")]
	pub MacOS:Option<MacOS::Struct>,
}
