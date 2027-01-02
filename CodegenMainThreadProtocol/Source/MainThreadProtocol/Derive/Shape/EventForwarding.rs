//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape::EventForwarding: derive the event-forwarding decision of a method
//!
//! ## Contract
//!
//! - `Fn(Event_Like:bool, Owner:&str, Has_Refresh:bool) -> String`: `None` for
//!   non-events, `RefreshRoute` with a refresh route, `RawOnly` for
//!   StockRenderer and `MountainAndSky` otherwise.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape`; the parent
//!   module owns the shared contract.

/// Derive the event-forwarding decision for one method.
pub fn Fn(Event_Like: bool, Owner: &str, Has_Refresh: bool) -> String {
	if !Event_Like {
		return "None".to_string();
	}

	if Has_Refresh {
		return "RefreshRoute".to_string();
	}

	if Owner == "StockRenderer" {
		"RawOnly".to_string()
	} else {
		"MountainAndSky".to_string()
	}
}
