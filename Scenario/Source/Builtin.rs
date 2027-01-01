//! # Scenario::Builtin: the built-in declarative scenarios
//!
//! ## Contract
//!
//! - `PRODUCTION_PARITY_PLAN`: the migrated production-parity plan scenario
//!   (`production-parity-plan`), declared in TOML under `Definition/`.
//! - `RUNTIME_PROBE`: the attach-only runtime probe scenario
//!   (`runtime-probe-attach`): DebugREPL readiness, workbench mount, CDP
//!   evaluation and extension-host log analysis. It never launches a process.
//! - `SELFTEST`: the no-launch runner selftest scenario (`runner-selftest`).
//! - `NEGATIVE_CONTROL`: the typed assertion negative-control scenario
//!   (`runner-negative-control`) proving wrong assertions fail.
//! - The packaged conformance scenarios (`conformance-*`): attach-only CDP
//!   definitions over `Observer` expressions and typed `Assertion` rules for
//!   status bar Prettier uniqueness, SCM Git provider/rows/stage-unstage,
//!   Prettier format-once, extension round trip (edit/toast/dialog/command once
//!   plus the run-scoped effect ledger and the Mountain DebugREPL `effects`
//!   snapshot), language provider uniqueness, DOM identity, terminal output and
//!   two extension-host kill/restart session-scope cycles.
//! - `CONFORMANCE_EXTENSION_SUITES`: the packaged upstream extension-host
//!   suites scenario (`conformance-extension-suites`): reads the Rest-staged
//!   `manifest.json` `extensions.suites` launch rows and starts the packaged
//!   app once per suite with that row's `Mountain Open` argv so the stock
//!   workbench runs the suite and exits through `nativeHost:exit` with the
//!   test runner's code.
//! - `CONFORMANCE_PACKAGE_BINDING`: the packaged package/process/extension
//!   binding scenario (`conformance-package-binding`) over the real launch
//!   evidence and the shared `ProductionParity::Binding` gate.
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
//!   through `--Scenario-Argument` or a TOML file path. The extension-suite
//!   scenario needs both `package_directory` and `manifest` overrides; a
//!   missing override fails the step naming the flag.

/// Embedded production-parity plan scenario.
pub const PRODUCTION_PARITY_PLAN: &str =
	include_str!("Definition/ProductionParityPlan.toml");

/// Embedded attach-only runtime probe scenario.
pub const RUNTIME_PROBE: &str = include_str!("Definition/RuntimeProbe.toml");

/// Embedded no-launch runner selftest scenario.
pub const SELFTEST: &str = include_str!("Definition/Selftest.toml");

/// Embedded typed assertion negative-control scenario.
pub const NEGATIVE_CONTROL: &str =
	include_str!("Definition/NegativeControl.toml");

/// Embedded packaged status bar conformance scenario.
pub const CONFORMANCE_STATUSBAR: &str =
	include_str!("Definition/ConformanceStatusBar.toml");

/// Embedded packaged SCM Git conformance scenario.
pub const CONFORMANCE_SCM_GIT: &str =
	include_str!("Definition/ConformanceScmGit.toml");

/// Embedded packaged Prettier format-once conformance scenario.
pub const CONFORMANCE_PRETTIER_FORMAT_ONCE: &str =
	include_str!("Definition/ConformancePrettierFormatOnce.toml");

/// Embedded packaged extension round-trip conformance scenario.
pub const CONFORMANCE_EXTENSION_ROUNDTRIP: &str =
	include_str!("Definition/ConformanceExtensionRoundtrip.toml");

/// Embedded packaged language provider conformance scenario.
pub const CONFORMANCE_LANGUAGE_PROVIDERS: &str =
	include_str!("Definition/ConformanceLanguageProviders.toml");

/// Embedded packaged DOM identity conformance scenario.
pub const CONFORMANCE_DOM_IDENTITY: &str =
	include_str!("Definition/ConformanceDomIdentity.toml");

/// Embedded packaged terminal conformance scenario.
pub const CONFORMANCE_TERMINAL: &str =
	include_str!("Definition/ConformanceTerminal.toml");

/// Embedded packaged extension-host log conformance scenario.
pub const CONFORMANCE_EXTENSION_HOST_LOG: &str =
	include_str!("Definition/ConformanceExtensionHostLog.toml");

/// Embedded packaged upstream extension-host suites conformance scenario.
pub const CONFORMANCE_EXTENSION_SUITES: &str =
	include_str!("Definition/ConformanceExtensionSuites.toml");

/// Embedded packaged session-scope restart conformance scenario.
pub const CONFORMANCE_SESSION_SCOPE_RESTART: &str =
	include_str!("Definition/ConformanceSessionScopeRestart.toml");

/// Embedded packaged package/process/extension binding conformance scenario.
pub const CONFORMANCE_PACKAGE_BINDING: &str =
	include_str!("Definition/ConformancePackageBinding.toml");

/// The TOML source of one built-in scenario.
pub fn Text(ID: &str) -> Option<&'static str> {

	match ID {
		"production-parity-plan" => Some(PRODUCTION_PARITY_PLAN),

		"runtime-probe-attach" => Some(RUNTIME_PROBE),

		"runner-selftest" => Some(SELFTEST),

		"runner-negative-control" => Some(NEGATIVE_CONTROL),

		"conformance-statusbar-prettier" => Some(CONFORMANCE_STATUSBAR),

		"conformance-scm-git-changes" => Some(CONFORMANCE_SCM_GIT),

		"conformance-prettier-format-once" => {
			Some(CONFORMANCE_PRETTIER_FORMAT_ONCE)
		},

		"conformance-extension-roundtrip" => {
			Some(CONFORMANCE_EXTENSION_ROUNDTRIP)
		},

		"conformance-language-providers" => {
			Some(CONFORMANCE_LANGUAGE_PROVIDERS)
		},

		"conformance-dom-identity" => Some(CONFORMANCE_DOM_IDENTITY),

		"conformance-terminal" => Some(CONFORMANCE_TERMINAL),

		"conformance-extension-host-log" => {
			Some(CONFORMANCE_EXTENSION_HOST_LOG)
		},

		"conformance-extension-suites" => {
			Some(CONFORMANCE_EXTENSION_SUITES)
		},

		"conformance-session-scope-restart" => {
			Some(CONFORMANCE_SESSION_SCOPE_RESTART)
		},

		"conformance-package-binding" => Some(CONFORMANCE_PACKAGE_BINDING),

		_ => None,
	}
}

/// The built-in scenario identifiers in catalog order.
pub fn Identifiers() -> Vec<&'static str> {

	vec![
		"production-parity-plan",

		"runtime-probe-attach",

		"runner-selftest",

		"runner-negative-control",

		"conformance-statusbar-prettier",

		"conformance-scm-git-changes",

		"conformance-prettier-format-once",

		"conformance-extension-roundtrip",

		"conformance-language-providers",

		"conformance-dom-identity",

		"conformance-terminal",

		"conformance-extension-host-log",

		"conformance-extension-suites",

		"conformance-session-scope-restart",

		"conformance-package-binding",
	]
}

/// Parses one built-in scenario definition.
pub fn Find(ID: &str) -> Option<Definition> {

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
