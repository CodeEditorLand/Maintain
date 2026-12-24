
//! # Build::Contract::Target::Detect: the Tauri triple of this machine
//!
//! ## What this is
//!
//! Reads the compile-time operating system and architecture and returns the
//! Tauri target triple they name.
//!
//! ## Why it exists
//!
//! The sidecar staging path is `Element/SideCar/<triple>/NODE/<version>`, so
//! the triple must be the one Tauri will look for. It is a compile-time
//! constant pair, so the answer is fixed for a given binary.
//!
//! ## What it refuses
//!
//! - A guessed triple: an unsupported pair panics with both halves named.
//! - A second spelling: each triple is written once.
//! - A renamed triple: the strings are Tauri's contract.
//!
//! Implementation detail: `test_known_platforms` is the discovery identity
//! of the case and is not renamed.

use std::env;

/// The Tauri target triple of the machine running this build.
pub fn Fn() -> Result<String, String> {
	let OS = env::consts::OS;

	let Arch = env::consts::ARCH;

	match (OS, Arch) {
		("windows", "x86_64") => Ok("x86_64-pc-windows-msvc".to_string()),

		("linux", "x86_64") => Ok("x86_64-unknown-linux-gnu".to_string()),

		("linux", "aarch64") => Ok("aarch64-unknown-linux-gnu".to_string()),

		("macos", "x86_64") => Ok("x86_64-apple-darwin".to_string()),

		("macos", "aarch64") => Ok("aarch64-apple-darwin".to_string()),

		_ => Err(format!("Unsupported OS-Arch for sidecar: {OS}-{Arch}")),
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn test_known_platforms() {
		// We cannot fully test this without a cross-compilation
		// environment, but the answer must look like a target triple.
		let Triple = Fn().expect("supported platform");

		let Valid = |Character:char| {
			Character.is_alphanumeric() || Character == '-' || Character == '_'
		};

		assert!(Triple.chars().all(Valid));

		// At least arch-vendor-os, so two hyphens.
		assert!(Triple.matches('-').count() >= 2);
	}
}
