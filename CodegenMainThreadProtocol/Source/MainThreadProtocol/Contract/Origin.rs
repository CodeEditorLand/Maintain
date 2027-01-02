//! # CodegenMainThreadProtocol::MainThreadProtocol::Contract::Origin: test whether an origin value is valid
//!
//! ## Contract
//!
//! - `Fn(Value:&str) -> bool`: true only for `ExtHost`, `MountainNative`,
//!   `Wind`, `Test`, `Native` and `Any`.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Contract`; the
//!   parent module owns the shared contract.

/// Tell whether an origin value is valid.
pub fn Fn(Value: &str) -> bool {
	matches!(
		Value,
		"ExtHost" | "MountainNative" | "Wind" | "Test" | "Native" | "Any"
	)
}
