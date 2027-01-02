//! # CodegenMainThreadProtocol::MainThreadProtocol::Contract::EventForwarding: test whether an event-forwarding value is valid
//!
//! ## Contract
//!
//! - `Fn(Value:&str) -> bool`: true only for `None`, `RawOnly`,
//!   `MountainAndSky` and `RefreshRoute`.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Contract`; the
//!   parent module owns the shared contract.

/// Tell whether an event-forwarding value is valid.
pub fn Fn(Value: &str) -> bool {
	matches!(Value, "None" | "RawOnly" | "MountainAndSky" | "RefreshRoute")
}
