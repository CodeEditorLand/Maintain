//! # Build::Rhai::Environment::Apply: write the map into the process
//!
//! ## What this is
//!
//! Sets every entry of a resolved environment map in the current process.
//!
//! ## Why it exists
//!
//! The build hands its child an environment, and the development run starts
//! a server that reads the process environment. Both need the resolved map
//! applied once, so the write happens in one place rather than per caller.
//!
//! ## What it refuses
//!
//! - A partial write: every entry is applied.
//! - A removed variable: the map adds and overrides, never unsets.

use std::collections::HashMap;

/// Apply every entry of `EnvironmentVariables` to the current process.
pub fn Fn(EnvironmentVariables:&HashMap<String, String>) {
	for (Key, Value) in EnvironmentVariables {
		// Safety: setting a variable during build orchestration only
		// modifies the process environment map, which does not violate
		// memory safety.
		unsafe {
			std::env::set_var(Key, Value);
		}
	}
}
