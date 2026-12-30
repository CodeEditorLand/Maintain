//! # ConfigurationCore::Binary::Sign: how each platform is signed
//!
//! ## Contract
//!
//! - `Struct`: the signing settings of each platform: optional `MacOS`,
//!   `Windows` and `Linux` blocks.
//! - `MUST` pin the serde keys `macos`, `windows` and `linux` (mechanism:
//!   `#[serde(rename)]`).
//! - `Schema index`: declares `Linux`, `MacOS` and `Windows` beside `Struct`.
//!
//! ## Limits
//!
//! - Declares settings only; it never signs. `Script::Release::Sign` consumes
//!   each platform's block on its own host (macOS `codesign`, Windows
//!   `signtool`, Linux `gpg`), and `Build::Driver::Export` verifies a
//!   pre-existing signature when an identity, certificate, certificate-store
//!   thumbprint or GPG key is non-empty.
//! - Does not load the configuration; `Configuration::Load` owns the reader.
//!
//! Because: the three platforms sign with different material, so each gets
//! its own typed block instead of a shared bag of keys.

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

use serde::Deserialize;
