//! # ConfigurationCore::Binary::Sign: how each platform is signed
//!
//! ## Contract
//!
//! - `BinarySign`: the signing settings of each platform: optional `MacOS`,
//!   `Windows` and `Linux` blocks.
//! - `MUST` pin the serde keys `macos`, `windows` and `linux` (mechanism:
//!   `#[serde(rename)]`).
//! - `Schema index`: declares `Linux`, `MacOS` and `Windows` beside
//!   `BinarySign`.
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
pub struct BinarySign {
	/// The macOS signing settings.
	#[serde(rename = "macos")]
	pub MacOS: Option<MacOS::SignMacOSRow>,

	/// The Windows signing settings.
	#[serde(rename = "windows")]
	pub Windows: Option<Windows::SignWindows>,

	/// The Linux signing settings.
	#[serde(rename = "linux")]
	pub Linux: Option<Linux::SignLinux>,
}

// Canonical ConfigurationCoreBinarySign Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	BinarySignKind,
	"ConfigurationCoreBinarySign",
	BinarySign,
	Columns = ["MacOS", "Windows", "Linux"]
);

/// Canonical Container row for one BinarySign.
pub type BinarySignContainer = Carrier::Row<BinarySignKind>;

impl BinarySign {
	/// Wraps this BinarySign row as one canonical Container row.
	pub fn As_Container(&self) -> BinarySignContainer {
		BinarySignContainer::From_Body(
			String::from("ConfigurationCoreBinarySign"),
			self.clone(),
		)
	}
}

use serde::Deserialize;
