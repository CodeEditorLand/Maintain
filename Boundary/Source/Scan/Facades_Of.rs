//! # Boundary::Scan::Facades_Of: cross-plane `pub use` facade lines
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<(usize, String)>`: cross-plane `pub use` facade lines,
//!   line-numbered; delegates to `Common::Boundary::Scan::Facades_Of::Fn`.
//!
//! ## Limits
//!
//! - Reads text, not a Rust AST; local barrel re-exports are not facades.

/// Cross-plane `pub use` facade lines found in Maintain source, line-numbered.
pub fn Fn(Text:&str) -> Vec<(usize, String)> {

	Common::Boundary::Scan::Facades_Of::Fn(Text)
}
