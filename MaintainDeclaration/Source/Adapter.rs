//! # MaintainDeclaration::Adapter: Maintain's declaration of how it is derived, gated, measured and applied
//!
//! ## Contract
//!
//! - `Fn() -> Store::Knowledge::Adapter::Type`: constructs Maintain's adapter
//!   row with its Apply, Derive, Gate and Metric commands, the `Maintain` id
//!   and element, the four phases and the `Element/Maintain` root.
//! - `MUST` the commands name the `Maintain` and `Store` Cargo packages and the
//!   phases are `derive`, `gate`, `measure`, `apply`.
//!
//! ## Limits
//!
//! - Pure data constructor: does not run the commands or validate the id.
//! - Unknown ids are rejected by the store, not here.

pub fn Fn() -> Store::Knowledge::Adapter::Type {

	Store::Knowledge::Adapter::Type {
		Apply: String::from("cargo test -p Maintain"),

		Derive: String::from("cargo test -p Store --test Model"),

		Element: String::from("Maintain"),

		Gate: String::from("cargo test -p Maintain"),

		ID: String::from("Maintain"),

		Metric: String::from("cargo test -p Maintain -- --list"),

		Phases: vec![
			String::from("derive"),

			String::from("gate"),

			String::from("measure"),

			String::from("apply"),
		],

		Root: String::from("Element/Maintain"),
	}
}
