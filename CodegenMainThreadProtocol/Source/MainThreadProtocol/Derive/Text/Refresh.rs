//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Text::Refresh: flatten one refresh route to canonical text
//!
//! ## Contract
//!
//! - `Fn(Refresh:Option<&Value>) -> String`: format
//!   `Feature|SkyChannel|MountainEffect`, or the empty string when the route is
//!   absent or null.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Text`;
//!   the parent module owns the shared contract.

/// Flatten one refresh route to its canonical text.
pub fn Fn(Refresh: Option<&Value>) -> String {
	match Refresh {
		Some(Route) if !Route.is_null() => {
			format!(
				"{}|{}|{}",
				Str(Route, "Feature"),
				Str(Route, "SkyChannel"),
				Str(Route, "MountainEffect"),
			)
		},

		_ => String::new(),
	}
}

use serde_json::Value;

use crate::MainThreadProtocol::Derive::Field::Str::Fn as Str;
