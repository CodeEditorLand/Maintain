
//! # Build::Rhai::Engine: the configured script engine
//!
//! ## What this is
//!
//! A Rhai engine with unbounded expression depth and operation count,
//! variable shadowing enabled, and the utility functions registered.
//!
//! ## Why it exists
//!
//! A build script is trusted code the repository owns, so the engine is
//! configured for reach rather than for sandboxing. One constructor means
//! every script runs on the same engine and sees the same functions.
//!
//! ## What it refuses
//!
//! - A second registration: `Register::Fn` is the only one.
//! - A silent limit: both bounds are stated explicitly, at zero.
//! - A fresh engine per call site: the caller keeps one.

use rhai::Engine;

use crate::Build::Rhai::Register;

/// Build a Rhai engine configured for build scripts.
pub fn Fn() -> Engine {
	let mut Engine = Engine::new();

	// Optimise the engine for script execution.
	Engine.set_max_expr_depths(0, 0);

	Engine.set_max_operations(0);

	Engine.set_allow_shadowing(true);

	// Register the utility functions scripts may call.
	Register::Fn(&mut Engine);

	Engine
}
