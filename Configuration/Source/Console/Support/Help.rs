//! # Console::Help: Print the `Commands` help table.
//!
//! ## Contract
//!
//! - `Fn`: Print the `Commands` help table.
//!
//! ## Limits
//!
//! - One leaf of `Console`; the parent module owns the shared contract.

/// Print the `Commands` help table.
pub fn Fn() {

	print!("{}", crate::Console::Commands::Help());
}
