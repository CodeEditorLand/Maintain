//! # CodegenMainThreadProtocol::MainThreadProtocol::Contract::Owner: test whether an owner name is valid
//!
//! ## Contract
//!
//! - `Fn(Owner:&str) -> bool`: true only for `StockRenderer`, `Mountain` and
//!   `Split`.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Contract`; the
//!   parent module owns the shared contract.

/// Tell whether an owner name is a valid ownership.
pub fn Fn(Owner: &str) -> bool {
	matches!(Owner, "StockRenderer" | "Mountain" | "Split")
}
