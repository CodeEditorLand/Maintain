
//! # Configuration::Binary::Sign::MacOS: the macOS signing settings
//!
//! ## What this is
//!
//! The signing identity, the entitlements file, the hardened-runtime switch
//! and the Gatekeeper assessment switch.
//!
//! ## Why it exists
//!
//! A macOS build that signs with the wrong identity, or without the hardened
//! runtime, is refused at launch rather than at build time. Naming the four
//! settings once makes that failure a configuration mistake a maintainer can
//! read.
//!
//! ## What it refuses
//!
//! - A secret: the identity is a name, and the material stays in the
//!   keychain.
//! - A derived key: `hardenedRuntime` keeps the file's camel spelling while
//!   every other key is pinned too.
//! - A default: an absent switch is `None`.

use serde::Deserialize;

/// The macOS signing settings.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The signing identity the build uses.
	#[serde(rename = "identity")]
	pub Identity:Option<String>,

	/// The entitlements file the build applies.
	#[serde(rename = "entitlements")]
	pub Entitlements:Option<String>,

	/// Whether the build enables the hardened runtime.
	#[serde(rename = "hardenedRuntime")]
	pub HardenedRuntime:Option<bool>,

	/// Whether the build asks Gatekeeper to assess the product.
	#[serde(rename = "gatekeeper_assess")]
	pub GatekeeperAssess:Option<bool>,
}
