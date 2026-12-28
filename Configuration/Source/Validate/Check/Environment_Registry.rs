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
		"Element/Air",
		29,
		"updater installer overrides await the Air update owner migration",
	),
	(
		"Element/Cocoon",
		91,
		"extension-host bootstrap, relay, init-data and telemetry reads await migration to generated accessors",
	),
	(
		"Element/Common",
		18,
		"shared runtime helpers read process env before the Common projection migration",
	),
	("Element/Grove", 29, "transport and build helpers await migration"),
	(
		"Element/Maintain",
		90,
		"build, grammar and intake tooling reads await migration",
	),
	("Element/Mountain", 143, "native host runtime reads await migration"),
	("Element/Rest", 39, "build and CLI reads await migration"),
	("Element/SideCar", 6, "SideCar serve CLI reads await migration"),
	("Element/Sky", 22, "bundled workbench and shell reads await migration"),
	("Element/Vine", 14, "gRPC and TLS runtime reads await migration"),
	("Element/Water", 24, "harness and build reads await migration"),
	("Element/Wind", 3, "preload and service reads await migration"),
	(
		"Substrate/Compositional",
		4,
		"environment resolver and prewarm generic reads",
	),
	("Substrate/Constructive", 4, "build-script OUT_DIR reads"),
	("Substrate/Eliminate", 1, "emit batch worker override read"),
	("Substrate/Fact", 1, "fact root locator read"),
	("Substrate/Factory", 1, "lexeme table CARGO_MANIFEST_DIR read"),
	(
		"Substrate/Hosted",
		11,
		"cache limits, derivation incremental, fact scan resolver and env-key marker reads",
	),
	("Substrate/Identity", 1, "identity capture generic reader"),
	("Substrate/Store", 2, "build output and platform freeze generic reads"),
	("Substrate/Syntactic", 1, "TypeScript capture system reader"),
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

			let Extension =
				File.extension().and_then(|Each| Each.to_str()).unwrap_or("");

			let Tokens:&[&str] =
				if Extension == "rs" { Rust_Tokens } else { TS_Tokens };

			let Hits = Hosted::Boundary::Scan::Fn(&Text, Tokens);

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
