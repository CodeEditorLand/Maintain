//! # Adapter: Maintain's declaration of how it is derived, gated, measured and applied
//!
//! ## What this is
//!
//! The Element's own adapter: the derive command, the gate that can fail, the
//! metric it moves and the apply command. A developer reads and edits this
//! declaration; the store records it as an `Adapter` row and the Console
//! observes it with `adapters` / `adapter <id>`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a pure data constructor; unknown ids are
//!   rejected by the store, not here.

pub fn Fn() -> Store::Adapter::Type {
	Store::Adapter::Type {
		Id:String::from("Maintain"),

		Element:String::from("Maintain"),

		Root:String::from("Element/Maintain"),

		Phases:vec![
			String::from("derive"),
			String::from("gate"),
			String::from("measure"),
			String::from("apply"),
		],

		Derive:String::from("cargo test -p Store --test Model"),

		Gate:String::from("cargo test -p Maintain"),

		Metric:String::from("cargo test -p Maintain -- --list"),

		Apply:String::from("cargo test -p Maintain"),
	}
}
