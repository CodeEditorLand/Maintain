//! # Boundary::Contract::ElementForbiddenFiles: artifact files no Element may keep
//!
//! ## Contract
//!
//! - `Const:[&str; 13]`: artifact files no Element may keep under its own tree
//!   (`Keys.json`, `Keys.rs`, `Classification.json`, `RouteState.json`,
//!   `Coverage.json`, `Policy.json`, `Schema.json`, `Dictionary.json`,
//!   `Protocol.json`, `Shortcuts.json`, `Parity.json`, `Replay.json`,
//!   `Unobservable.json`).
//!
//! ## Limits
//!
//! - A constant list; `Elements::Fn` reads it.

/// Artifact files no Element may keep under its own tree.
pub const Const:[&str; 13] = [
	"Keys.json",

	"Keys.rs",

	"Classification.json",

	"RouteState.json",

	"Coverage.json",

	"Policy.json",

	"Schema.json",

	"Dictionary.json",

	"Protocol.json",

	"Shortcuts.json",

	"Parity.json",

	"Replay.json",

	"Unobservable.json",
];
