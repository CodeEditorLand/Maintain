//! # Configuration::Binary::Sign: how each platform is signed
//!
//! ## What this is
//!
//! One block per platform that signs a product: macOS, Windows and Linux.
//!
//! ## Why it exists
//!
//! The three platforms sign for different reasons and with different
//! material, so each one gets its own typed block instead of a shared bag of
//! keys.
//!
//! ## What it refuses
//!
//! - A shared block: a key that means one thing on one platform would mean
//!   another elsewhere.
//! - A secret: the blocks name where the material comes from.
//! - A derived key: every field pins the shipped spelling.

use serde::Deserialize;

pub mod Linux;

pub mod MacOS;

pub mod Windows;

/// The signing settings of each platform.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The macOS signing settings.
	#[serde(rename = "macos")]
	pub MacOS:Option<MacOS::Struct>,

	/// The Windows signing settings.
	#[serde(rename = "windows")]
	pub Windows:Option<Windows::Struct>,

	/// The Linux signing settings.
	#[serde(rename = "linux")]
	pub Linux:Option<Linux::Struct>,
}
