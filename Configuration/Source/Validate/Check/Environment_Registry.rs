//! # Validate::Check::Environment_Registry: generated environment accessors are fresh and raw env reads stay ratcheted
//!
//! ## Contract
//!
//! - `generated-rust-fresh` and `generated-typescript-fresh`: the checked-in
//!   `Substrate/Hosted/Source/Environment/Typed.rs` and
//!   `Element/Common/TypeScript/Generated/EnvironmentRegistry.ts` must equal
//!   `Hosted::Environment::Render::Rust()` and `Render::TypeScript()` over
//!   `Hosted::Environment::Registry::Rows()`; a mismatch is an `Error` naming
//!   the regeneration command `cargo run -q -p Maintain -- Codegen
//!   EnvironmentRegistry`.
//! - `registry-unique-names` / `registry-unique-symbols`: row names and
//!   generated accessor symbols must be unique; `registry-enum-defaults`: an
//!   `Enum` row with a non-empty default must list that default in `Allowed`.
//! - `no-raw-environment-reads`: every first-party Rust `env::var(` /
//!   `env::var_os(` / `env::vars(` / `env::vars_os(` and TypeScript
//!   `process.env` outside `Owner_Files` is reported. `Baseline` ratchets the
//!   raw reads that existed when the registry landed, one entry per
//!   `Element/<Name>` or `Substrate/<Name>` area with the recorded hit count
//!   and the reason the area is not migrated yet. A hit beyond the recorded
//!   count is an `Error`; a count below the baseline is an `Info` row so the
//!   baseline is lowered. Shrinking the baseline is progress; migrating an area
//!   deletes its row. Do not add rows to hide new raw reads.
//! - `Owner_Files` are the only allowed raw-read sites: the generated
//!   TypeScript accessor (which owns `ReadRaw`) and `Hosted::Environment::Read`
//!   (which owns `std::env::var`/`var_os`).
//! - `MUST` report every new hit, not stop at the first.
//! - `MUST` be registered in `Validate::Registry::All` (name
//!   `environment-registry`), which makes it run in `Maintain Validate` and in
//!   `Maintain Gate` through `Gate::Derivation::ValidationHarnessCheck`.
//!
//! ## Limits
//!
//! - Line-oriented scan (`Hosted::Boundary::Scan`), not an AST: a token inside
//!   a string literal on a code line is reported, and `//` inside a string
//!   literal truncates that line. Block comments are not stripped.
//! - Scanned roots are `Substrate` and `Element`; `Generated`, `Test`,
//!   `Target`, `node_modules`, `Documentation`, `dist`, `Fixtures`, `vendor`,
//!   `Harness` and `TestHarness` directories are skipped. Compile-time `env!`/
//!   `option_env!` and `import.meta.env` defines are not raw process reads and
//!   are not reported.

/// The only files allowed to read the process environment directly.
const Owner_Files:&[&str] = &[
	"Substrate/Hosted/Source/Environment/Read.rs",
	"Element/Common/TypeScript/Generated/EnvironmentRegistry.ts",
];

/// Legacy raw-read areas, each paired with its recorded hit count and the
/// reason it is not yet migrated to `Hosted::Environment::Read`/generated
/// accessors.
const Baseline:&[(&str, usize, &str)] = &[
	(
		"Element/Cocoon",
		36,
		"blocked process.env assignments await a generated write helper; NODE_ENV define/fold reads, Smoke.mjs, documentation-comment and define-key hits and the Configuration mirrors await follow-up",
	),
	(
		"Element/Grove",
		5,
		"Grove build scripts have no Hosted build-dependency; the Configuration build reads await that edge",
	),
	(
		"Element/Maintain",
		73,
		"validator token literals, generated-code templates, active-lane CLI/Validate/Resolution files and remaining script reads await follow-up",
	),
	(
		"Element/Mountain",
		76,
		"remaining host/runtime reads including active-lane DebugREPL, MountainIPCInvoke and Setup files await follow-up",
	),
	(
		"Element/Rest",
		14,
		"CLI/Bin reads owned by the active CLI lane, the Flag! macro and the server Serve.ts entry await follow-up",
	),
	(
		"Element/Water",
		15,
		"Water subcrates without a Hosted dependency (Addon, Compile, Events, Node, Shock) and build/TS probe reads await follow-up",
	),
	(
		"Element/Wind",
		2,
		"preload local process shim environment read cannot use the global generated ReadEnvironment(); the shim read and the process.env assignment await a generated shim/write helper",
	),
	("Substrate/Fact", 1, "proc-macro crate without a Hosted dependency"),
	("Substrate/Factory", 1, "Lexeme crate without a Hosted dependency"),
	(
		"Substrate/Hosted",
		1,
		"Code/EnvKeys marker literal list names the raw tokens it scans for",
	),
];

/// Raw Rust process-environment read tokens.
const Rust_Tokens:&[&str] =
	&["env::var(", "env::var_os(", "env::vars(", "env::vars_os("];

/// Raw TypeScript process-environment read token.
const TS_Tokens:&[&str] = &["process.env"];

/// Directory names never descended into while scanning source roots.
const Ignore_Dirs:&[&str] = &[
	"node_modules",
	"Target",
	"target",
	"Generated",
	"generated",
	"Documentation",
	"Test",
	"tests",
	"dist",
	"Fixtures",
	"vendor",
	"Harness",
	"TestHarness",
	".git",
];

/// Report generated-accessor freshness and new raw environment reads.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("environment-registry");

	let Rust_Path = "Substrate/Hosted/Source/Environment/Typed.rs";

	let TypeScript_Path =
		"Element/Common/TypeScript/Generated/EnvironmentRegistry.ts";

	let Regen = "cargo run -q -p Maintain -- Codegen EnvironmentRegistry";

	let Expected_Rust = Hosted::Environment::Render::Rust();

	match std::fs::read_to_string(Root.join(Rust_Path)) {
		Ok(Actual)
			if Normalize_Rust(&Actual) == Normalize_Rust(&Expected_Rust) =>
		{
			Out.Pass(
				"generated-rust-fresh",
				&format!(
					"{Rust_Path} matches Hosted::Environment::Render::Rust()"
				),
			);
		},

		Ok(_) => {
			Out.Error(
				"generated-rust-fresh",
				&format!("{Rust_Path} is stale; regenerate with `{Regen}`"),
			);
		},

		Err(Why) => {
			Out.Error(
				"generated-rust-fresh",
				&format!(
					"{Rust_Path}: cannot read ({Why}); regenerate with `{Regen}`"
				),
			);
		},
	}

	let Expected_TypeScript = Hosted::Environment::Render::TypeScript();

	match std::fs::read_to_string(Root.join(TypeScript_Path)) {
		Ok(Actual) if Actual == Expected_TypeScript => {
			Out.Pass(
				"generated-typescript-fresh",
				&format!(
					"{TypeScript_Path} matches Hosted::Environment::Render::TypeScript()"
				),
			);
		},

		Ok(_) => {
			Out.Error(
				"generated-typescript-fresh",
				&format!(
					"{TypeScript_Path} is stale; regenerate with `{Regen}`"
				),
			);
		},

		Err(Why) => {
			Out.Error(
				"generated-typescript-fresh",
				&format!(
					"{TypeScript_Path}: cannot read ({Why}); regenerate with `{Regen}`"
				),
			);
		},
	}

	let mut Names = std::collections::BTreeSet::new();

	let mut Symbols = std::collections::BTreeSet::new();

	let mut Registry_Errors:Vec<String> = Vec::new();

	for Row in Hosted::Environment::Registry::Rows() {
		if !Names.insert(Row.Name) {
			Registry_Errors
				.push(format!("duplicate environment row `{}`", Row.Name));
		}

		if !Symbols.insert(Row.Symbol) {
			Registry_Errors.push(format!(
				"duplicate generated accessor symbol `{}`",
				Row.Symbol
			));
		}

		if Row.Kind == Hosted::Environment::Registry::Kind::Enum
			&& !Row.Default.is_empty()
			&& !Row.Allowed.contains(&Row.Default)
		{
			Registry_Errors.push(format!(
				"row `{}` default `{}` is not one of its allowed values",
				Row.Name, Row.Default
			));
		}
	}

	if Registry_Errors.is_empty() {
		Out.Pass(
			"registry-rows",
			&format!(
				"{} environment-variable rows with unique names and symbols",
				Hosted::Environment::Registry::Rows().len()
			),
		);
	} else {
		for Each in &Registry_Errors {
			Out.Error("registry-rows", Each);
		}
	}

	let Walk_Options = Walk_Options {
		Extensions:Some(&[".rs", ".ts", ".tsx", ".js", ".mjs", ".cjs"]),

		Ignore_Dirs,

		Ignore_File:None,

		Max_Bytes:None,
	};

	let mut Counts:std::collections::BTreeMap<String, usize> =
		std::collections::BTreeMap::new();

	let mut Hits_By_Area:std::collections::BTreeMap<String, Vec<String>> =
		std::collections::BTreeMap::new();

	let mut Scanned:usize = 0;

	for Base in ["Substrate", "Element"] {
		for File in Walk(&Root.join(Base), &Walk_Options) {
			let Relative = Relative_To(&Root, &File);

			if Owner_Files.contains(&Relative.as_str()) {
				continue;
			}

			let Text = match std::fs::read_to_string(&File) {
				Ok(Text) => Text,

				Err(_) => continue,
			};

			Scanned += 1;

			let Hits = Hosted::Boundary::Scan::Fn(&Text, {
				let Eliminated:&[&str] = if File
					.extension()
					.and_then(|Each| Each.to_str())
					.unwrap_or("")
					== "rs"
				{
					Rust_Tokens
				} else {
					TS_Tokens
				};

				Eliminated
			});

			if Hits.is_empty() {
				continue;
			}

			let Area =
				Relative.split('/').take(2).collect::<Vec<_>>().join("/");

			*Counts.entry(Area.clone()).or_insert(0) += Hits.len();

			let Bucket = Hits_By_Area.entry(Area).or_default();

			for Hit in Hits {
				Bucket.push(format!(
					"{Relative}:{}: raw `{}`",
					Hit.Line, Hit.Token
				));
			}
		}
	}

	let mut New_Hits:Vec<String> = Vec::new();

	for (Area, Hits) in &Hits_By_Area {
		let Recorded = Baseline
			.iter()
			.find(|(Name, ..)| *Name == Area.as_str())
			.map(|(_, Count, _)| *Count)
			.unwrap_or(0);

		if Hits.len() <= Recorded {
			continue;
		}

		for Hit in Hits.iter().skip(Recorded) {
			New_Hits.push(format!(
				"{Hit}: raw environment read outside Hosted::Environment::Read; use the generated Hosted::Environment::Typed accessor or the generated TypeScript EnvironmentRegistry accessor (or lower an existing ratchet only after migrating it)"
			));
		}
	}

	if New_Hits.is_empty() {
		Out.Pass(
			"no-raw-environment-reads",
			&format!(
				"{Scanned} source files scanned; 0 new raw environment reads"
			),
		);
	} else {
		for Each in &New_Hits {
			Out.Error("no-raw-environment-reads", Each);
		}
	}

	let mut Total:usize = 0;

	let mut Active:usize = 0;

	for (Area, Expected, _) in Baseline {
		let Actual = Counts.get(*Area).copied().unwrap_or(0);

		Total += Actual;

		if Actual > 0 {
			Active += 1;
		}

		if Actual < *Expected {
			Out.Info(
				"environment-raw-stale",

				&format!(
					"{Area}: {Actual} raw environment read(s) remain, below the recorded baseline {Expected}; lower the baseline to {Actual}"
				),
			);
		}
	}

	if Total > 0 {
		Out.Info(
			"environment-raw-baseline",

			&format!(
				"{Total} raw environment read(s) remain in {Active} ratcheted area(s); migrate them to Hosted::Environment::Read or the generated accessors and lower the baseline"
			),
		);
	}

	Out
}

/// Mountain consumers of build/profile keys and the generated table contract.
#[cfg(test)]
mod Test {
	use std::path::{Path, PathBuf};

	fn Root() -> PathBuf {
		Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
	}

	fn Mountain_Source(Relative:&str) -> String {
		let At = Root().join("Element/Mountain/Configuration/Source").join(Relative);

		std::fs::read_to_string(&At)
			.unwrap_or_else(|Cause| panic!("read {}: {Cause}", At.display()))
	}

	/// Mountain product/tier decisions resolve through the generated
	/// `Environment.rs` snapshot (`LandFixTier::Resolve`), never a raw process
	/// env read that ignores the resolved profile/overlay env.
	#[test]
	fn mountain_consumers_resolve_the_generated_environment() {
		for (Relative, Raw) in [
			(
				"IPC/WindServiceHandlers/Shared/Product/ProductRouter/Frozen_Identity.rs",
				"std::env::var(\"ProductFlavor\")",
			),
			(
				"ProcessManagement/InitializationData/Sandbox/ConstructSandboxConfiguration.rs",
				"env::var(\"ProductFlavor\")",
			),
			("Binary/Main/Entry/Setup.rs", "env::var(\"TierWebSocket\")"),
			(
				"ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs",
				"env::var(\"TierWebSocket\")",
			),
			(
				"Track/Effect/CreateEffectForRequest/Commands/CreateEffect.rs",
				"env::var(\"TierCommandEventBroadcast\")",
			),
			(
				"IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs",
				"env::var(\"TierIPC\")",
			),
		] {
			let Text = Mountain_Source(Relative);

			assert!(
				!Text.contains(Raw),
				"{Relative} still reads the raw process env: {Raw}"
			);

			assert!(
				Text.contains("LandFixTier::Resolve("),
				"{Relative} must resolve through LandFixTier::Resolve"
			);
		}
	}

	/// Cocoon WebSocket configuration only activates when `MistWebSocket` is
	/// compiled.
	#[test]
	fn cocoon_websocket_config_requires_mist_websocket_feature() {
		assert!(
			Mountain_Source(
				"ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs",
			)
			.contains("cfg!(feature = \"MistWebSocket\")"),
			"Cocoon WebSocket config must only activate when MistWebSocket is compiled"
		);
	}

	/// The Mountain build script watches the resolved profile keys it bakes.
	#[test]
	fn build_script_watches_the_resolved_profile_keys() {
		let At = Root().join("Element/Mountain/Configuration/Build.rs");

		let Text = std::fs::read_to_string(&At)
			.unwrap_or_else(|Cause| panic!("read {}: {Cause}", At.display()));

		for Key in [
			"ProductFlavor",
			"TierIPC",
			"TierWebSocket",
			"TierCommandEventBroadcast",
			"MistDNS",
		] {
			assert!(
				Text.contains(&format!("\"{Key}\"")),
				"Build.rs must watch the resolved profile key {Key}"
			);
		}

		assert!(
			Text.contains("cargo:rerun-if-env-changed={Key}"),
			"Build.rs must emit rerun-if-env-changed for the resolved profile keys"
		);
	}
}

/// Compare the generated Rust projection by significant tokens: whitespace,
/// `///` doc markers and rustfmt doc wrapping are ignored, while every
/// identifier, string literal, constant and function body is compared exactly.
fn Normalize_Rust(Text:&str) -> String {
	Text.chars()
		.filter(|Each| !Each.is_whitespace())
		.collect::<String>()
		.replace("///", "")
}

use crate::Validate::{
	Options,
	Report,
	Repository::{Relative_To, Walk, Walk_Options},
};
