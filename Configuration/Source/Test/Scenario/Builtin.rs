//! # Test::Scenario::Builtin: the built-in declarative scenarios
//!
//! ## Contract
//!
//! - `PRODUCTION_PARITY_PLAN`: the migrated production-parity plan scenario
//!   (`production-parity-plan`), declared in TOML under `Definition/`.
//! - `RUNTIME_PROBE`: the attach-only runtime probe scenario
//!   (`runtime-probe-attach`): DebugREPL readiness, workbench mount, CDP
//!   evaluation and extension-host log analysis. It never launches a process.
//! - `SELFTEST`: the no-launch runner selftest scenario (`runner-selftest`).
//! - `Text(ID)` returns the embedded TOML source for one identifier; `Find(ID)`
//!   parses it through `Schema::Parse`; `Identifiers()` lists the built-in
//!   identifiers.
//! - `MUST` keep each built-in a pure declarative TOML document; adding a
//!   built-in is one embedded constant and one `Text` arm.
//!
//! ## Limits
//!
//! - Built-ins are compiled into Maintain; a scenario that needs a different
//!   package directory, extension source, port or log directory overrides it
//!   through `--Scenario-Argument` or a TOML file path.

/// Embedded production-parity plan scenario.
pub const PRODUCTION_PARITY_PLAN:&str =
	include_str!("Definition/ProductionParityPlan.toml");

/// Embedded attach-only runtime probe scenario.
pub const RUNTIME_PROBE:&str = include_str!("Definition/RuntimeProbe.toml");

/// Embedded no-launch runner selftest scenario.
pub const SELFTEST:&str = include_str!("Definition/Selftest.toml");

/// The TOML source of one built-in scenario.
pub fn Text(ID:&str) -> Option<&'static str> {
	match ID {
		"production-parity-plan" => Some(PRODUCTION_PARITY_PLAN),

		"runtime-probe-attach" => Some(RUNTIME_PROBE),

		"runner-selftest" => Some(SELFTEST),

		_ => None,
	}
}

/// The built-in scenario identifiers in catalog order.
pub fn Identifiers() -> Vec<&'static str> {
	vec!["production-parity-plan", "runtime-probe-attach", "runner-selftest"]
}

/// Parses one built-in scenario definition.
pub fn Find(ID:&str) -> Option<Definition> {
	Text(ID).and_then(|Source| Schema::Parse(Source).ok())
}

/// Parses every built-in scenario definition.
pub fn All() -> Result<Vec<Definition>, String> {
	let mut Definitions = Vec::new();

	for ID in Identifiers() {
		let Some(Source) = Text(ID) else {
			continue;
		};

		Definitions.push(Schema::Parse(Source)?);
	}

	Ok(Definitions)
}

use super::{Model::Definition, Schema};
