//! # Fixture::Environment::Verify::Is_Test: Whether a module path names a test fixture rather than product source.
//!
//! ## Contract
//!
//! - `Fn`: Whether a module path names a test fixture rather than product
//!   source.
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Verify`; the parent module owns the
//!   shared contract.

/// Whether a module path names a test fixture rather than product source.
pub fn Fn(Module:&str) -> bool {

	let Segments:Vec<&str> = Module.split('/').collect();

	if Segments
		.iter()
		.any(|Each| matches!(*Each, "test" | "tests" | "__tests__"))

	{
		return true;
	}

	let Name = Segments.last().copied().unwrap_or("");

	Name.ends_with(".test.ts")

		|| Name.ends_with(".test.tsx")

		|| Name.ends_with(".test.mts")
}
