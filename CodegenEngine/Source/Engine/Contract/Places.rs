//! # CodegenEngine::Engine::Contract::Places: every path the projection is written to
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Directory:&Path) -> Vec<PathBuf>`: every path the
//!   projection is written to: the evidence copy and the consumer copy.
//!
//! ## Limits
//!
//! - Reads the consumer directories from `Constants::Consumers::Const`.

/// Every path the projection is written to: the evidence copy and the
/// consumer copy.
pub fn Fn(LandRoot: &Path, Directory: &Path) -> Vec<PathBuf> {
	let mut Places: Vec<PathBuf> = vec![Directory.join("IPCStat.ts")];

	for Each in super::Constants::Consumers::Const {
		Places.push(LandRoot.join(Each).join("IPCStat.ts"));
	}

	Places
}

use std::path::{Path, PathBuf};
