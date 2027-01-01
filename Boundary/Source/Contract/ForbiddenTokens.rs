//! # Boundary::Contract::ForbiddenTokens: artifacts Maintain must never reference
//!
//! ## Contract
//!
//! - `Const:[&str; 9]`: research/driver artifacts Maintain must never reference
//!   (`Keys.json`, `Research/`, `Classification.json`, `RouteState.json`,
//!   `Coverage.json`, `Parity.json`, `Replay.json`, `Unobservable.json`, `Water
//!   Emit`). Product `Keys.rs` modules and the generated
//!   `Configuration/Generated/Fact/Keys.rs` table are product-owned, not
//!   research artifacts; the retired research `Keys.rs` fixture is gone.
//!
//! ## Limits
//!
//! - A constant list; `Scan::Scan_Text::Fn` reads it.

/// Research/driver artifacts Maintain must never reference.
pub const Const:[&str; 9] = [
	"Keys.json",

	"Research/",

	"Classification.json",

	"RouteState.json",

	"Coverage.json",

	"Parity.json",

	"Replay.json",

	"Unobservable.json",

	"Water Emit",
];
