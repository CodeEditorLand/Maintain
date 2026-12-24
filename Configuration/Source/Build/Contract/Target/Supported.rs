
//! # Build::Contract::Target::Supported: every platform a release covers
//!
//! ## What this is
//!
//! The four platforms a release build supports, each with its triple, its
//! human-readable name and its support flag.
//!
//! ## Why it exists
//!
//! A release plan prints the platforms it covers, so the list has to exist
//! once rather than per verb. It is the only place a supported triple is
//! stated.
//!
//! ## What it refuses
//!
//! - A renamed triple: the strings are Tauri's contract.
//! - A hidden platform: every supported one is listed.
//! - A second table: `Target::Current` answers the host, not this.

use crate::Build::Contract::Target::Architecture::Struct;

/// Every platform a release build supports.
pub fn Fn() -> Vec<Struct> {
	vec![
		Struct {
			Triple:"aarch64-apple-darwin".to_string(),

			Name:"macOS (Apple Silicon)".to_string(),

			IsSupported:true,
		},
		Struct {
			Triple:"x86_64-apple-darwin".to_string(),

			Name:"macOS (Intel)".to_string(),

			IsSupported:true,
		},
		Struct {
			Triple:"x86_64-unknown-linux-gnu".to_string(),

			Name:"Linux (x86_64)".to_string(),

			IsSupported:true,
		},
		Struct {
			Triple:"x86_64-pc-windows-msvc".to_string(),

			Name:"Windows (x86_64)".to_string(),

			IsSupported:true,
		},
	]
}
