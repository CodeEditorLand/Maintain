//! # Boundary::Contract::ElementForbiddenTokens: artifacts no Element may reference
//!
//! ## Contract
//!
//! - `Const:[&str; 11]`: research/driver artifacts every product Element must
//!   never reference (`Keys.json`, `Keys.rs`, `Research/`, `ResearchKeys`,
//!   `Classification.json`, `Policy.json`, `Schema.json`, `Dictionary.json`,
//!   `Protocol.json`, `Shortcuts.json`, `RouteState.json`).
//!
//! ## Limits
//!
//! - A constant list; `Elements::Fn` scans with it through
//!   `Scan::Scan_Tokens::Fn`.

/// Research/driver artifacts every product Element must never reference.
pub const Const:[&str; 11] = [
	"Keys.json",

	"Keys.rs",

	"Research/",

	"ResearchKeys",

	"Classification.json",

	"Policy.json",

	"Schema.json",

	"Dictionary.json",

	"Protocol.json",

	"Shortcuts.json",

	"RouteState.json",
];
