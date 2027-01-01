//! # Boundary::Contract::ElementForbiddenTokens: artifacts no Element may reference
//!
//! ## Contract
//!
//! - `Const:[&str; 10]`: research/driver artifacts every product Element must
//!   never reference (`Keys.json`, `Research/`, `ResearchKeys`,
//!   `Classification.json`, `Policy.json`, `Schema.json`, `Dictionary.json`,
//!   `Protocol.json`, `Shortcuts.json`, `RouteState.json`). Product `Keys.rs`
//!   modules and the generated `Fact/Keys.rs` table are product-owned; research
//!   keys are caught by `Keys.json`, `Research/` and `ResearchKeys`.
//!
//! ## Limits
//!
//! - A constant list; `Elements::Fn` scans with it through
//!   `Scan::Scan_Tokens::Fn`.

/// Research/driver artifacts every product Element must never reference.
pub const Const:[&str; 10] = [
	"Keys.json",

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
