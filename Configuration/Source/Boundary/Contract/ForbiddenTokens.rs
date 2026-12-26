//! # Boundary::Contract::ForbiddenTokens: artifacts Maintain must never reference
//!
//! ## Contract
//!
//! - `Const:[&str; 10]`: research/driver/Water artifacts Maintain must never
//!   reference (`Keys.json`, `Keys.rs`, `Research/`, `Classification.json`,
//!   `RouteState.json`, `Coverage.json`, `Parity.json`, `Replay.json`,
//!   `Unobservable.json`, `Water Emit`).
//!
//! ## Limits
//!
//! - A constant list; `Scan::Scan_Text::Fn` reads it.

/// Research/driver/Water artifacts Maintain must never reference.
pub const Const:[&str; 10] = [
	"Keys.json",

	"Keys.rs",

	"Research/",

	"Classification.json",

	"RouteState.json",

	"Coverage.json",

	"Parity.json",

	"Replay.json",

	"Unobservable.json",

	"Water Emit",
];
