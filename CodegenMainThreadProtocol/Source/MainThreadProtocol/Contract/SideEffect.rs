//! # CodegenMainThreadProtocol::MainThreadProtocol::Contract::SideEffect: test whether a side-effect value is valid
//!
//! ## Contract
//!
//! - `Fn(Value:&str) -> bool`: true only for `None`, `StockOnly`,
//!   `MountainOnly` and `NonOverlapping`.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Contract`; the
//!   parent module owns the shared contract.

/// Tell whether a side-effect value is valid.
pub fn Fn(Value: &str) -> bool {
	matches!(Value, "None" | "StockOnly" | "MountainOnly" | "NonOverlapping")
}
