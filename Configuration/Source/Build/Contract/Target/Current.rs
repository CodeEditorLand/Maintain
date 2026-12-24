
//! # Build::Contract::Target::Current: the platform this binary was built for
//!
//! ## What this is
//!
//! The triple, name and support flag of the host, chosen by the
//! compile-time architecture and operating system.
//!
//! ## Why it exists
//!
//! A release plan asks which platform it is running on before it decides
//! whether to build. The answer is a compile-time constant, so it belongs
//! beside the table it selects from.
//!
//! ## What it refuses
//!
//! - A guessed platform: an unknown pair reports `unknown` and `false`.
//! - A renamed triple: the strings are Tauri's contract.
//! - A runtime probe: the `cfg` predicates are the answer.

use crate::Build::Contract::Target::Architecture::Struct;

/// The platform this binary was compiled for.
pub fn Fn() -> Struct {
	#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
	return Struct {
		Triple:"aarch64-apple-darwin".to_string(),

		Name:"macOS (Apple Silicon)".to_string(),

		IsSupported:true,
	};

	#[cfg(all(target_arch = "x86_64", target_os = "macos"))]
	return Struct {
		Triple:"x86_64-apple-darwin".to_string(),

		Name:"macOS (Intel)".to_string(),

		IsSupported:true,
	};

	#[cfg(all(target_arch = "x86_64", target_os = "linux"))]
	return Struct {
		Triple:"x86_64-unknown-linux-gnu".to_string(),

		Name:"Linux (x86_64)".to_string(),

		IsSupported:true,
	};

	#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
	return Struct {
		Triple:"x86_64-pc-windows-msvc".to_string(),

		Name:"Windows (x86_64)".to_string(),

		IsSupported:true,
	};

	#[cfg(not(any(
		all(target_arch = "aarch64", target_os = "macos"),
		all(target_arch = "x86_64", target_os = "macos"),
		all(target_arch = "x86_64", target_os = "linux"),
		all(target_arch = "x86_64", target_os = "windows"),
	)))]
	return Struct {
		Triple:"unknown".to_string(),

		Name:"Unknown".to_string(),

		IsSupported:false,
	};
}
