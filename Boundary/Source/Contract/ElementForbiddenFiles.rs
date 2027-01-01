//! # Boundary::Contract::ElementForbiddenFiles: artifact files no Element may keep
//!
//! ## Contract
//!
//! - `Const:[&str; 12]`: artifact files no Element may keep under its own tree
//!   (`Keys.json`, `Classification.json`, `RouteState.json`, `Coverage.json`,
//!   `Policy.json`, `Schema.json`, `Dictionary.json`, `Protocol.json`,
//!   `Shortcuts.json`, `Parity.json`, `Replay.json`, `Unobservable.json`).
//!   Product `Keys.rs` modules are not research artifacts and are allowed.
//!
//! ## Limits
//!
//! - A constant list; `Elements::Fn` reads it.

/// Artifact files no Element may keep under its own tree.
pub const Const:[&str; 12] = [
	"Keys.json",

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
