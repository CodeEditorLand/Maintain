//! # Derivation::TestBuild: static contract and build-only provenance for the upstream test-build system
//!
//! ## Contract
//!
//! - `Input { Root }`: the Land root holding the authored test-build contract
//!   sources listed in `Inputs`: Rest's staged harness list
//!   (`Test/Stage/Harness.rs`), Rest's default test root
//!   (`Test/Gate/Roots.rs`), Maintain's explicit test-build axis
//!   (`Build/Driver/CLI/Environment/Test_Build.rs`), the root `package.json`,
//!   the Rest-owned declarative applicability overlay
//!   (`Element/Rest/Test/Upstream/Applicability/land.json`), the Sky harness
//!   directory (`Element/Sky/Source/Workbench/TestHarness`), the Rest-owned
//!   upstream entry scripts (`Element/Rest/Test/Upstream/{Run.mjs,Build.ps1,
//!   ElectronOracle.mjs}`) and the Mountain-owned test entry scripts
//!   (`Element/Mountain/Test/Run.ps1`,
//!   `Element/Mountain/Test/App/TauriIPCTransport.test.mjs`). The shared
//!   runtime harness under `Script/Test/{run.mjs,lib,lanes,test}` is the one
//!   delegated implementation, not a second owner entry. It also fingerprints
//!   the element-local test program declarations
//!   (`Element/Rest|Mountain|Cocoon/Configuration/Test/Program.json`) and the
//!   Rest build-program source constants (`Test/Build/Program.rs`).
//! - `Fingerprint` digests every declared input through
//!   `Provenance::Digest::Input`; any missing input is an `Error::Input` naming
//!   the path. A change to any harness asset, pin, script, overlay rule or
//!   default changes the key.
//! - `Derive` is pure and read-only. It validates the authored contract and
//!   returns a typed `Output` with counts and deterministic `Problems`:
//!   - Harness: Rest's `Harness::Files` list has no duplicates, contains every
//!     required real-Mocha asset (`REQUIRED_HARNESS`), every staged asset
//!     exists non-empty under the Sky harness directory, and every harness file
//!     except `NOT_STAGED` (`README.md`, `selftest.mjs`) is staged. The list
//!     and the directory are compared as sets so drift in either direction is
//!     reported (`harness-*`).
//!   - Dependencies: root `devDependencies` pin every `TEST_DEV_DEPENDENCIES`
//!     entry to the exact upstream-compatible version, none of them leaks into
//!     product `dependencies`, every `TEST_SCRIPTS` entry has its exact command
//!     and no package lifecycle hook invokes `Script/Test`,
//!     `Element/Rest/Test/Upstream` or `Element/Mountain/Test`, or enables
//!     `LandTestMode` or `TestStage` (`test-dependency-*`, `test-script-*`,
//!     `test-lifecycle-hook`, `package-json-invalid`).
//!   - Applicability overlay: `schema` is `land.test.applicability.v1`,
//!     `profile`/`description` are non-empty, `generatedFrom` is a non-empty
//!     string array, `rules` is non-empty with unique `id`, relative
//!     `vs/...*.test` `module`, a class from `APPLICABILITY_CLASSES`, non-empty
//!     `reason`/`evidence`, at least one declared title or regex source, no
//!     duplicate title within a rule or across rules for the same module, and
//!     only `REQUIRES_KEYS` with their documented shapes (`applicability-*`).
//!   - Defaults: Maintain's `DEFAULT_ROOTS` equals Rest's `Roots::Const`;
//!     Maintain's `DEFAULT_HARNESS_REL` resolves to the Sky harness directory
//!     containing `harness.html` (`default-*`).
//!   - Element-local test programs: Rest, Mountain and Cocoon each declare
//!     `land.test.program.v1` manifests with non-empty `programs`, unique ids,
//!     owner equal to the declaring element, non-empty kind/gate, and every
//!     program declaring the boolean `default: false`. The Rest build program
//!     (`land.test.build.rest`) must be `kind: build`, `feature: TestStage`,
//!     `gate: LandTestMode=1`, `featureGate { cargo: TestStage, default: false,
//!     env: LandTestMode }`, BuildOnly artifact `out/vs/land-test/
//!     test-build.json` and certificate `out/vs/land-test/
//!     test-build.certificate.json`, schemas `{ artifact: 1, manifest: 2,
//!     runtime: 1, certificate: Land.Certificate/1 }`, consumers including
//!     Mountain and Cocoon. Each consumer element must declare at least one
//!     program consuming `out/vs/land-test/test-build.json` with manifest
//!     schema 2, artifact schema 1 and runtime schema 1 (`test-program-*`).
//! - `Provenance` stamps the canonical `Land.Certificate/1` fields: generator
//!   `Maintain TestBuildContract`, the catalog regeneration command,
//!   `BuildOnly` policy, the digest rows of every declared input as `Inputs`,
//!   findings, six invariants (`ContractConsistent`, `HarnessAssetsComplete`,
//!   `TestDependenciesPinned`, `ApplicabilityOverlayValid`, `DefaultsAligned`,
//!   `TestProgramsDefaultOff`) and metadata recording that only authored
//!   contract sources were attested.
//! - `Artifacts` emits one canonical certificate at
//!   `Target/land-test/TestBuildContract.certificate.json`. The path is under
//!   `Target/`, so the row is `BuildOnly`: it is never checked in, is emitted
//!   only by an explicit `Machine::Emit` / `Derivations Emit --Only
//!   Maintain.TestBuildContract`, and the catalog `Check` is a no-op. The
//!   catalog/ledger `Certificate` link stays empty (like other rows without a
//!   checked-in certificate) because the generic registry and provenance gates
//!   require a linked certificate file to exist; the output row still declares
//!   the build-only path and `BuildOnly` policy.
//!
//! ## Limits
//!
//! - This domain attests the *authored* contract, not a staged build tree: it
//!   does not read `out/vs/land-test/manifest.json`, `test-runtime.json` or a
//!   packaged `BUILD.json`, and it does not execute any test. Behavioural
//!   evidence stays with the test runners and their reports.
//! - The Rust sources are read as text for their `const` declarations (harness
//!   list, default root, default harness directory); a renamed constant is
//!   reported as unreadable rather than silently passing.
//! - `REQUIRED_HARNESS`, the dependency pins and the script commands are policy
//!   constants owned here; the harness directory and Rest's `Harness::Files`
//!   remain the single lists of assets and are checked against each other.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use Hosted::{
	Certificate::{DigestRow, Invariant},
	Derivation::{
		Artifact,
		Certificate,
		Context,
		Domain as DerivationDomain,
		Error,
		Finding,
		Fingerprint,
		Machine,
		Severity,
	},
};

/// Stable derivation domain id.
pub const Domain_ID:&str = "Maintain.TestBuildContract";

/// Derivation version; bump when the validated shape or emitted certificate
/// can change.
pub const Domain_Version:&str = "test-build-contract/1";

/// Producer recorded in the certificate and generation ledger.
pub const Generator:&str = "Maintain TestBuildContract";

/// Exact catalog command that re-emits the build-only certificate.
pub const Regen_Command:&str = "cargo run -q -p Maintain -- Derivations Emit --Only Maintain.TestBuildContract";

/// Build-only canonical certificate emitted by this domain, relative to the
/// Land root. Never checked in.
pub const Certificate_Relative:&str =
	"Target/land-test/TestBuildContract.certificate.json";

/// Rest's staged harness file list (the single harness asset list).
pub const Harness_Manifest_Relative:&str =
	"Element/Rest/Configuration/Source/Test/Stage/Harness.rs";

/// Rest's default upstream test root.
pub const Roots_Source_Relative:&str =
	"Element/Rest/Configuration/Source/Test/Gate/Roots.rs";

/// Maintain's explicit test-build axis.
pub const Test_Axis_Relative:&str = "Element/Maintain/Configuration/Source/Build/Driver/CLI/Environment/Test_Build.rs";

/// Root package manifest holding the test-only devDependencies and scripts.
pub const Package_Relative:&str = "package.json";

/// Rest-owned declarative applicability overlay consumed by the Node lane.
pub const Applicability_Relative:&str =
	"Element/Rest/Test/Upstream/Applicability/land.json";

/// Sky harness source directory (the single harness asset tree).
pub const Harness_Dir_Relative:&str =
	"Element/Sky/Source/Workbench/TestHarness";

/// Rest-owned upstream test entry runner (delegates to shared `Script/Test`).
pub const Upstream_Run_Relative:&str = "Element/Rest/Test/Upstream/Run.mjs";

/// Rest-owned opt-in upstream test-stage build script.
pub const Upstream_Build_Relative:&str = "Element/Rest/Test/Upstream/Build.ps1";

/// Rest-owned opt-in Electron oracle entry.
pub const Upstream_Oracle_Relative:&str =
	"Element/Rest/Test/Upstream/ElectronOracle.mjs";

/// Mountain-owned opt-in cargo test driver.
pub const Mountain_Run_Relative:&str = "Element/Mountain/Test/Run.ps1";

/// Mountain-owned opt-in runtime IPC transport test.
pub const Mountain_IPC_Test_Relative:&str =
	"Element/Mountain/Test/App/TauriIPCTransport.test.mjs";

/// Rest-owned element-local test program declaration.
pub const Rest_Program_Relative:&str =
	"Element/Rest/Configuration/Test/Program.json";

/// Rest build-program source constants (declaration companion).
pub const Rest_Program_Source_Relative:&str =
	"Element/Rest/Configuration/Source/Test/Build/Program.rs";

/// Mountain-owned element-local test program declaration.
pub const Mountain_Program_Relative:&str =
	"Element/Mountain/Configuration/Test/Program.json";

/// Cocoon-owned element-local test program declaration.
pub const Cocoon_Program_Relative:&str =
	"Element/Cocoon/Configuration/Test/Program.json";

/// Element-local test program declaration schema.
pub const Test_Program_Schema:&str = "land.test.program.v1";

/// Rest build-program id declared in its element-local test program manifest.
pub const Rest_Build_Program_ID:&str = "land.test.build.rest";

/// Build artifact path declared by the Rest build program (BuildOnly under
/// `<Target>`).
pub const Build_Artifact_Relative:&str = "out/vs/land-test/test-build.json";

/// Build certificate path declared by the Rest build program (BuildOnly under
/// `<Target>`).
pub const Build_Certificate_Relative:&str =
	"out/vs/land-test/test-build.certificate.json";

/// Applicability overlay schema id shared with
/// `Script/Test/lib/applicability.mjs`.
pub const Applicability_Schema:&str = "land.test.applicability.v1";

/// Declared inputs of the derivation.
pub const Inputs:&[&str] = &[
	Harness_Manifest_Relative,
	Roots_Source_Relative,
	Test_Axis_Relative,
	Package_Relative,
	Applicability_Relative,
	Harness_Dir_Relative,
	Upstream_Run_Relative,
	Upstream_Build_Relative,
	Upstream_Oracle_Relative,
	Mountain_Run_Relative,
	Mountain_IPC_Test_Relative,
	Rest_Program_Relative,
	Rest_Program_Source_Relative,
	Mountain_Program_Relative,
	Cocoon_Program_Relative,
];

/// Assets the real-Mocha harness requires in `<out>/vs/land-test/`.
pub const REQUIRED_HARNESS:&[&str] = &[
	"harness.html",
	"runner.js",
	"bridge.js",
	"assert.js",
	"vendor/mocha.js",
	"vendor/mocha.css",
	"vendor/sinon-esm.js",
	"vendor/sinon-test-es.js",
	"vendor/xterm.mjs",
	"vendor/iconv-lite-umd.js",
	"vendor/jschardet.min.js",
];

/// Harness directory entries that are never staged into a package.
pub const NOT_STAGED:&[&str] = &["README.md", "selftest.mjs"];

/// Test-only root `devDependencies` pins (exact versions).
pub const TEST_DEV_DEPENDENCIES:&[(&str, &str)] = &[
	("mocha", "10.8.2"),
	("sinon", "12.0.1"),
	("sinon-test", "4.0.0"),
	("@xterm/xterm", "6.1.0-beta.340"),
	("@vscode/iconv-lite-umd", "0.7.1"),
	("jschardet", "3.1.4"),
	("asar", "3.0.3"),
	("@vscode/diff", "0.0.2-184"),
	("@anthropic-ai/claude-agent-sdk", "0.3.341"),
];

/// Root package scripts that expose the runners explicitly (never automatic).
pub const TEST_SCRIPTS:&[(&str, &str)] = &[
	(
		"Test:Build:Upstream",
		"pwsh -NoProfile -File Element/Rest/Test/Upstream/Build.ps1",
	),
	("Test:Cocoon", "pnpm --filter @codeeditorland/cocoon test"),
	("Test:Mountain", "pwsh -NoProfile -File Element/Mountain/Test/Run.ps1"),
	("Test:Mountain:App", "node Element/Mountain/Test/App/FunctionalSmoke.mjs"),
	(
		"Test:Mountain:IPC",
		"node --test Element/Mountain/Test/App/TauriIPCTransport.test.mjs",
	),
	(
		"Test:Oracle:Electron",
		"node Element/Rest/Test/Upstream/ElectronOracle.mjs",
	),
	("Test:Upstream", "node Element/Rest/Test/Upstream/Run.mjs"),
	(
		"Test:Upstream:Browser",
		"node Element/Rest/Test/Upstream/Run.mjs --lane browser",
	),
	(
		"Test:Upstream:Node",
		"node Element/Rest/Test/Upstream/Run.mjs --lane node",
	),
	("Test:Upstream:Self", "node --test Script/Test/test"),
];

/// Package lifecycle hooks that must never run upstream tests automatically.
pub const LIFECYCLE_SCRIPTS:&[&str] = &[
	"preinstall",
	"install",
	"postinstall",
	"prepare",
	"prepack",
	"postpack",
	"prepublish",
	"prepublishOnly",
];

/// Tokens that must never appear in a package lifecycle hook command: they
/// would run test entry points or enable test staging automatically.
pub const LIFECYCLE_FORBIDDEN_TOKENS:&[&str] = &[
	"Script/Test",
	"Element/Rest/Test/Upstream",
	"Element/Mountain/Test",
	"LandTestMode",
	"TestStage",
];

/// Allowed applicability rule classes, mirrored from
/// `APPLICABILITY_CLASSES` in `Script/Test/lib/applicability.mjs`.
pub const APPLICABILITY_CLASSES:&[&str] = &[
	"intentional-variant",
	"intentional-branding",
	"environment-prerequisite",
	"known-upstream-defect",
];

/// Allowed `requires` keys, mirrored from `REQUIRES_KEYS` in
/// `Script/Test/lib/applicability.mjs`.
pub const REQUIRES_KEYS:&[&str] =
	&["brandProfile", "variant", "capabilities", "fixture"];

/// Typed input of the test-build contract derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
	/// Land repository root.
	pub Root:PathBuf,
}

/// Typed in-memory output: the contract counts this domain validated.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	/// Harness files Rest stages into `<out>/vs/land-test/`.
	pub Harness_Files:usize,

	/// Staged harness files under `vendor/`.
	pub Harness_Vendor_Files:usize,

	/// Test-only root devDependencies that match their exact pin.
	pub Test_Dev_Dependencies:usize,

	/// Root test runner scripts that match their exact command.
	pub Test_Scripts:usize,

	/// Declared applicability rules.
	pub Applicability_Rules:usize,

	/// Declared exact applicability titles across all rules.
	pub Applicability_Titles:usize,

	/// Declared element-local test programs across Rest, Mountain and Cocoon.
	pub Test_Programs:usize,

	/// Deterministic contract problems; empty means every check holds.
	pub Problems:Vec<String>,
}

impl Output {
	/// Whether the authored test-build contract is consistent.
	pub fn Ok(&self) -> bool { self.Problems.is_empty() }
}

fn Digest_Rows(Root:&Path) -> Vec<DigestRow> {
	Inputs
		.iter()
		.map(|Declared| crate::Provenance::Digest::Input(Root, Declared))
		.collect()
}

fn Read_Text(Root:&Path, Relative:&str) -> Result<String, Error> {
	let At = Root.join(Relative);

	std::fs::read_to_string(&At).map_err(|Why| {
		Error::Input(
			Domain_ID,
			format!("test-build contract input `{Relative}`: {Why}"),
		)
	})
}

/// Collect every double-quoted string in `Text`, honouring backslash escapes.
fn Quoted_Strings(Text:&str) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	let mut Chars = Text.chars();

	let mut In_String = false;

	let mut Current = String::new();

	while let Some(Each) = Chars.next() {
		if In_String {
			if Each == '"' {
				Out.push(std::mem::take(&mut Current));

				In_String = false;
			} else if Each == '\\' {
				if let Some(Next) = Chars.next() {
					Current.push(Next);
				}
			} else {
				Current.push(Each);
			}
		} else if Each == '"' {
			In_String = true;
		}
	}

	Out
}

/// Read the string literals of a `const ... Files ... = &[ ... ];` declaration.
fn Extract_String_Array(Source:&str, Anchor:&str) -> Option<Vec<String>> {
	let At = Source.find(Anchor)?;

	let Rest = &Source[At..];

	let After = &Rest[Rest.find('=')?..];

	let Open = After.find('[')?;

	let Close = After[Open..].find(']')?;

	Some(Quoted_Strings(&After[Open + 1..Open + Close]))
}

/// Read the first string literal after a `const NAME:&str =` anchor.
fn Extract_Const_String(Source:&str, Anchor:&str) -> Option<String> {
	let At = Source.find(Anchor)?;

	let Rest = &Source[At + Anchor.len()..];

	Quoted_Strings(Rest).into_iter().next()
}

/// Collect every regular file below `Dir` as forward-slash relative paths.
fn Collect_Files(
	Dir:&Path,

	Prefix:&str,

	Out:&mut Vec<String>,
) -> std::io::Result<()> {
	let mut Entries =
		std::fs::read_dir(Dir)?.collect::<Result<Vec<_>, std::io::Error>>()?;

	Entries.sort_by_key(|Each| Each.file_name());

	for Entry in Entries {
		let Name = Entry.file_name().to_string_lossy().replace('\\', "/");

		let Relative = match Prefix.is_empty() {
			true => Name,

			false => format!("{Prefix}/{Name}"),
		};

		let Kind = Entry.file_type()?;

		if Kind.is_dir() {
			Collect_Files(&Entry.path(), &Relative, Out)?;
		} else if Kind.is_file() {
			Out.push(Relative);
		}
	}

	Ok(())
}

/// Validate Rest's staged harness list against the Sky harness directory.
fn Check_Harness(
	Root:&Path,

	Source:&str,

	Problems:&mut Vec<String>,
) -> (usize, usize) {
	let Staged = match Extract_String_Array(Source, "const Files") {
		Some(Files) if !Files.is_empty() => Files,

		_ => {
			Problems.push(String::from(
				"harness-list-unreadable: Rest Harness.rs declares no readable \
				 `Files` string array",
			));

			Vec::new()
		},
	};

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Name in &Staged {
		if !Seen.insert(Name.clone()) {
			Problems.push(format!(
				"harness-duplicate-entry: `{Name}` is listed twice by Rest \
				 Harness::Files"
			));
		}
	}

	for Required in REQUIRED_HARNESS {
		if !Seen.contains(*Required) {
			Problems.push(format!(
				"harness-required-missing: `{Required}` is required by the \
				 real-Mocha harness but not staged by Rest Harness::Files"
			));
		}
	}

	let Dir = Root.join(Harness_Dir_Relative);

	let mut Actual:Vec<String> = Vec::new();

	if let Err(Why) = Collect_Files(&Dir, "", &mut Actual) {
		Problems.push(format!(
			"harness-directory-unreadable: {Harness_Dir_Relative}: {Why}"
		));
	} else {
		let Present:BTreeSet<String> = Actual
			.into_iter()
			.filter(|Name| !NOT_STAGED.contains(&Name.as_str()))
			.collect();

		for Name in &Staged {
			match std::fs::metadata(Dir.join(Name)) {
				Ok(Meta) if Meta.is_file() && Meta.len() > 0 => {},

				Ok(Meta) if Meta.is_file() => {
					Problems.push(format!(
						"harness-empty-asset: `{Name}` is zero bytes under \
					 {Harness_Dir_Relative}"
					))
				},

				Ok(_) => {
					Problems.push(format!(
						"harness-missing-asset: `{Name}` is listed by Rest \
					 Harness::Files but is not a file under \
					 {Harness_Dir_Relative}"
					))
				},

				Err(_) => {
					Problems.push(format!(
						"harness-missing-asset: `{Name}` is listed by Rest \
					 Harness::Files but absent from {Harness_Dir_Relative}"
					))
				},
			}
		}

		for Name in &Present {
			if !Seen.contains(Name) {
				Problems.push(format!(
					"harness-not-staged: `{Name}` exists under \
					 {Harness_Dir_Relative} but is not listed by Rest \
					 Harness::Files"
				));
			}
		}
	}

	let Vendor =
		Staged.iter().filter(|Name| Name.starts_with("vendor/")).count();

	(Staged.len(), Vendor)
}

/// Validate root `package.json` test pins, scripts and lifecycle isolation.
fn Check_Package(Source:&str, Problems:&mut Vec<String>) -> (usize, usize) {
	let JSON:serde_json::Value = match serde_json::from_str(Source) {
		Ok(Value) => Value,

		Err(Why) => {
			Problems.push(format!(
				"package-json-invalid: root package.json is not valid JSON: \
				 {Why}"
			));

			return (0, 0);
		},
	};

	let Dev =
		JSON.get("devDependencies").and_then(serde_json::Value::as_object);

	let Deps = JSON.get("dependencies").and_then(serde_json::Value::as_object);

	let Scripts = JSON.get("scripts").and_then(serde_json::Value::as_object);

	let mut Pinned = 0usize;

	for (Name, Version) in TEST_DEV_DEPENDENCIES {
		match Dev
			.and_then(|Map| Map.get(*Name))
			.and_then(serde_json::Value::as_str)
		{
			Some(Actual) if Actual == *Version => Pinned += 1,

			Some(Actual) => {
				Problems.push(format!(
					"test-dependency-drift: devDependencies[{Name}] is \
				 `{Actual}`, expected `{Version}`"
				))
			},

			None => {
				Problems.push(format!(
					"test-dependency-missing: devDependencies[{Name}] must be \
				 pinned to `{Version}`"
				))
			},
		}

		if Deps.is_some_and(|Map| Map.contains_key(*Name)) {
			Problems.push(format!(
				"test-dependency-product-leak: `{Name}` must stay a \
				 devDependency, not a product dependency"
			));
		}
	}

	let mut Present = 0usize;

	for (Name, Command) in TEST_SCRIPTS {
		match Scripts
			.and_then(|Map| Map.get(*Name))
			.and_then(serde_json::Value::as_str)
		{
			Some(Actual) if Actual == *Command => Present += 1,

			Some(Actual) => {
				Problems.push(format!(
					"test-script-drift: scripts[{Name}] is `{Actual}`, expected \
				 `{Command}`"
				))
			},

			None => {
				Problems.push(format!(
					"test-script-missing: scripts[{Name}] must be `{Command}`"
				))
			},
		}
	}

	if let Some(Map) = Scripts {
		for Name in LIFECYCLE_SCRIPTS {
			if let Some(Command) =
				Map.get(*Name).and_then(serde_json::Value::as_str)
			{
				if LIFECYCLE_FORBIDDEN_TOKENS
					.iter()
					.any(|Token| Command.contains(Token))
				{
					Problems.push(format!(
						"test-lifecycle-hook: scripts[{Name}] must not run \
						 upstream tests or enable test staging: `{Command}`"
					));
				}
			}
		}
	}

	(Pinned, Present)
}

/// Validate the declarative applicability overlay's authored shape.
fn Check_Applicability(
	Source:&str,

	Problems:&mut Vec<String>,
) -> (usize, usize) {
	let JSON:serde_json::Value = match serde_json::from_str(Source) {
		Ok(Value) => Value,

		Err(Why) => {
			Problems.push(format!(
				"applicability-invalid-json: overlay is not valid JSON: {Why}"
			));

			return (0, 0);
		},
	};

	match JSON.get("schema").and_then(serde_json::Value::as_str) {
		Some(Schema) if Schema == Applicability_Schema => {},

		Some(Other) => {
			Problems.push(format!(
				"applicability-schema: schema `{Other}` is not \
			 `{Applicability_Schema}`"
			))
		},

		None => {
			Problems.push(String::from(
				"applicability-schema: overlay has no `schema` string",
			))
		},
	}

	for Field in ["profile", "description"] {
		if JSON
			.get(Field)
			.and_then(serde_json::Value::as_str)
			.map(str::trim)
			.unwrap_or("")
			.is_empty()
		{
			Problems.push(format!(
				"applicability-field: `{Field}` must be a non-empty string"
			));
		}
	}

	match JSON.get("generatedFrom").and_then(serde_json::Value::as_array) {
		Some(Items)
			if !Items.is_empty()
				&& Items.iter().all(|Each| {
					Each.as_str().is_some_and(|Text| !Text.trim().is_empty())
				}) => {},

		_ => {
			Problems.push(String::from(
				"applicability-field: `generatedFrom` must be a non-empty array \
			 of non-empty strings",
			))
		},
	}

	let Rules = match JSON.get("rules").and_then(serde_json::Value::as_array) {
		Some(Rules) if !Rules.is_empty() => Rules,

		_ => {
			Problems.push(String::from(
				"applicability-rules: `rules` must be a non-empty array",
			));

			return (0, 0);
		},
	};

	let mut Seen_IDs:BTreeSet<String> = BTreeSet::new();

	let mut Seen_Titles:BTreeSet<(String, String)> = BTreeSet::new();

	let mut Titles = 0usize;

	for (Index, Rule) in Rules.iter().enumerate() {
		let Label = Rule
			.get("id")
			.and_then(serde_json::Value::as_str)
			.map(str::to_string)
			.unwrap_or_else(|| format!("rules[{Index}]"));

		let ID = Rule
			.get("id")
			.and_then(serde_json::Value::as_str)
			.unwrap_or("")
			.trim();

		if ID.is_empty() {
			Problems.push(format!(
				"applicability-rule: {Label}: `id` must be a non-empty string"
			));
		} else if !Seen_IDs.insert(ID.to_string()) {
			Problems.push(format!("applicability-rule: duplicate id `{ID}`"));
		}

		let Module = Rule
			.get("module")
			.and_then(serde_json::Value::as_str)
			.unwrap_or("");

		if !(Module.starts_with("vs/")
			&& Module.ends_with(".test")
			&& !Module.contains('\\')
			&& !Module.contains(".."))
		{
			Problems.push(format!(
				"applicability-rule: {Label}: `module` `{Module}` must be a \
				 relative `vs/.../*.test` upstream module id"
			));
		}

		match Rule.get("class").and_then(serde_json::Value::as_str) {
			Some(Class) if APPLICABILITY_CLASSES.contains(&Class) => {},

			Some(Class) => {
				Problems.push(format!(
					"applicability-rule: {Label}: class `{Class}` is not one of {}",
					APPLICABILITY_CLASSES.join(", ")
				))
			},

			None => {
				Problems.push(format!(
					"applicability-rule: {Label}: `class` is required"
				))
			},
		}

		for Field in ["reason", "evidence"] {
			if Rule
				.get(Field)
				.and_then(serde_json::Value::as_str)
				.map(str::trim)
				.unwrap_or("")
				.is_empty()
			{
				Problems.push(format!(
					"applicability-rule: {Label}: `{Field}` must be a \
					 non-empty string"
				));
			}
		}

		let mut Rule_Titles:Vec<String> = Vec::new();

		if let Some(Value) = Rule.get("title") {
			match Value.as_str() {
				Some(Title) if !Title.is_empty() => {
					Rule_Titles.push(Title.to_string())
				},

				_ => {
					Problems.push(format!(
						"applicability-rule: {Label}: `title` must be a non-empty \
					 string"
					))
				},
			}
		}

		if let Some(Value) = Rule.get("titles") {
			match Value.as_array() {
				Some(Items) => {
					for Item in Items {
						match Item.as_str() {
							Some(Title) if !Title.is_empty() => {
								if Rule_Titles.iter().any(|Seen| Seen == Title)
								{
									Problems.push(format!(
										"applicability-rule: {Label}: \
										 duplicate title `{Title}`"
									));
								} else {
									Rule_Titles.push(Title.to_string());
								}
							},

							_ => {
								Problems.push(format!(
									"applicability-rule: {Label}: every `titles` \
								 entry must be a non-empty string"
								))
							},
						}
					}
				},

				None => {
					Problems.push(format!(
						"applicability-rule: {Label}: `titles` must be an array \
					 of exact test titles"
					))
				},
			}
		}

		let mut Patterns = 0usize;

		for Field in ["titleRegex", "titlePatterns"] {
			if let Some(Value) = Rule.get(Field) {
				match Value {
					serde_json::Value::String(Pattern)
						if !Pattern.is_empty() =>
					{
						Patterns += 1;
					},

					serde_json::Value::Array(Items) => {
						for Item in Items {
							match Item.as_str() {
								Some(Pattern) if !Pattern.is_empty() => {
									Patterns += 1;
								},

								_ => {
									Problems.push(format!(
										"applicability-rule: {Label}: every \
									 `{Field}` entry must be a non-empty regex \
									 source"
									))
								},
							}
						}
					},

					_ => {
						Problems.push(format!(
							"applicability-rule: {Label}: `{Field}` must be a \
						 regex source or array of sources"
						))
					},
				}
			}
		}

		if Rule_Titles.is_empty() && Patterns == 0 {
			Problems.push(format!(
				"applicability-rule: {Label}: declares no \
				 title/titles/titleRegex/titlePatterns"
			));
		}

		for Title in &Rule_Titles {
			if !Seen_Titles.insert((Module.to_string(), Title.clone())) {
				Problems.push(format!(
					"applicability-rule: {Label}: title `{Title}` is already \
					 claimed for module `{Module}`"
				));
			}
		}

		Titles += Rule_Titles.len();

		if let Some(Requires) = Rule.get("requires") {
			match Requires.as_object() {
				Some(Map) => {
					for (Key, Value) in Map {
						match Key.as_str() {
							"brandProfile" | "variant" => {
								let Valid = match Value {
									serde_json::Value::String(Text) => {
										!Text.trim().is_empty()
									},

									serde_json::Value::Array(Items) => {
										!Items.is_empty()
											&& Items.iter().all(|Item| {
												Item.as_str().is_some_and(
													|Text| {
														!Text.trim().is_empty()
													},
												)
											})
									},

									_ => false,
								};

								if !Valid {
									Problems.push(format!(
										"applicability-rule: {Label}: \
										 requires.{Key} must be a non-empty \
										 string or array of strings"
									));
								}
							},

							"capabilities" => {
								let Valid = Value.as_object().is_some_and(
									|Capabilities| {
										!Capabilities.is_empty()
											&& Capabilities.values().all(
												serde_json::Value::is_boolean,
											)
									},
								);

								if !Valid {
									Problems.push(format!(
										"applicability-rule: {Label}: \
										 requires.capabilities must map \
										 capability names to booleans"
									));
								}
							},

							"fixture" => {
								let Valid =
									Value.as_object().is_some_and(|Fixture| {
										let Path_Ok = Fixture
											.get("path")
											.and_then(serde_json::Value::as_str)
											.is_some_and(|Path| {
												!Path.trim().is_empty()
											});

										let SHA_Ok = Fixture
											.get("sha256")
											.and_then(serde_json::Value::as_str)
											.is_some_and(|SHA| {
												SHA.len() == 64
													&& SHA.chars().all(|Each| {
														Each.is_ascii_hexdigit()
															&& !Each
																.is_ascii_uppercase(
																)
													})
											});

										Path_Ok && SHA_Ok
									});

								if !Valid {
									Problems.push(format!(
										"applicability-rule: {Label}: \
										 requires.fixture must be {{ path, \
										 sha256 }} with a 64-character \
										 lowercase hex digest"
									));
								}
							},

							Other => {
								Problems.push(format!(
									"applicability-rule: {Label}: unknown requires \
								 key `{Other}` (allowed: {})",
									REQUIRES_KEYS.join(", ")
								))
							},
						}
					}
				},

				None => {
					Problems.push(format!(
						"applicability-rule: {Label}: `requires` must be an object"
					))
				},
			}
		}
	}

	(Rules.len(), Titles)
}

fn Program_String<'a>(Value:&'a serde_json::Value, Key:&str) -> &'a str {
	Value.get(Key).and_then(serde_json::Value::as_str).unwrap_or("")
}

/// Validate the element-local test program declarations (Rest build program,
/// Mountain/Cocoon consumers) and their default-off gating.
fn Check_Test_Programs(Root:&Path, Problems:&mut Vec<String>) -> usize {
	let Declarations:[(&str, &str); 3] = [
		("Rest", Rest_Program_Relative),
		("Mountain", Mountain_Program_Relative),
		("Cocoon", Cocoon_Program_Relative),
	];

	let mut Seen_IDs:BTreeSet<String> = BTreeSet::new();

	let mut Total = 0usize;

	let mut Rest_Build_Found = false;

	for (Element, Relative) in Declarations {
		let Text = match std::fs::read_to_string(Root.join(Relative)) {
			Ok(Text) => Text,

			Err(Why) => {
				Problems.push(format!(
					"test-program-unreadable: {Element} `{Relative}`: {Why}"
				));

				continue;
			},
		};

		let JSON:serde_json::Value = match serde_json::from_str(&Text) {
			Ok(Value) => Value,

			Err(Why) => {
				Problems.push(format!(
					"test-program-invalid-json: {Element} `{Relative}`: {Why}"
				));

				continue;
			},
		};

		if Program_String(&JSON, "schema") != Test_Program_Schema {
			Problems.push(format!(
				"test-program-schema: {Element} schema `{}` is not \
				 `{Test_Program_Schema}`",
				Program_String(&JSON, "schema")
			));
		}

		if Program_String(&JSON, "element") != Element {
			Problems.push(format!(
				"test-program-element: {Element} declares element `{}`",
				Program_String(&JSON, "element")
			));
		}

		let Programs =
			match JSON.get("programs").and_then(serde_json::Value::as_array) {
				Some(Programs) if !Programs.is_empty() => Programs,

				_ => {
					Problems.push(format!(
						"test-program-list: {Element} has no non-empty `programs` \
					 array"
					));

					continue;
				},
			};

		let mut Consumer = false;

		for (Index, Program) in Programs.iter().enumerate() {
			Total += 1;

			let ID = Program_String(Program, "id");

			let Label = if ID.is_empty() {
				format!("{Element}.programs[{Index}]")
			} else {
				ID.to_string()
			};

			if ID.is_empty() {
				Problems.push(format!(
					"test-program-id: {Label}: `id` must be a non-empty string"
				));
			} else if !Seen_IDs.insert(ID.to_string()) {
				Problems.push(format!(
					"test-program-duplicate-id: `{ID}` is declared more than once"
				));
			}

			if Program_String(Program, "kind").is_empty() {
				Problems.push(format!(
					"test-program-kind: {Label}: `kind` must be a non-empty \
					 string"
				));
			}

			if Program_String(Program, "owner") != Element {
				Problems.push(format!(
					"test-program-owner: {Label}: owner `{}` is not `{Element}`",
					Program_String(Program, "owner")
				));
			}

			if Program_String(Program, "gate").is_empty() {
				Problems.push(format!(
					"test-program-gate: {Label}: `gate` must be a non-empty \
					 string"
				));
			}

			match Program.get("default").and_then(serde_json::Value::as_bool) {
				Some(false) => {},

				Some(true) => {
					Problems.push(format!(
						"test-program-default-on: {Label}: every test program \
					 must declare `default: false`"
					))
				},

				None => {
					Problems.push(format!(
						"test-program-default-missing: {Label}: `default` must be \
					 the boolean false"
					))
				},
			}

			if Element == "Rest" && ID == Rest_Build_Program_ID {
				Rest_Build_Found = true;

				if Program_String(Program, "kind") != "build" {
					Problems.push(format!(
						"test-program-rest-build: {Label}: kind must be `build`"
					));
				}

				if Program_String(Program, "feature") != "TestStage" {
					Problems.push(format!(
						"test-program-rest-build: {Label}: feature must be \
						 `TestStage`"
					));
				}

				if Program_String(Program, "gate") != "LandTestMode=1" {
					Problems.push(format!(
						"test-program-rest-build: {Label}: gate must be \
						 `LandTestMode=1`"
					));
				}

				let Gate = Program
					.get("featureGate")
					.and_then(serde_json::Value::as_object);

				let Gate_Ok = Gate.is_some_and(|Gate| {
					Gate.get("cargo").and_then(serde_json::Value::as_str)
						== Some("TestStage")
						&& Gate
							.get("default")
							.and_then(serde_json::Value::as_bool)
							== Some(false)
						&& Gate.get("env").and_then(serde_json::Value::as_str)
							== Some("LandTestMode")
				});

				if !Gate_Ok {
					Problems.push(format!(
						"test-program-rest-build: {Label}: featureGate must be \
						 {{ cargo: TestStage, default: false, env: \
						 LandTestMode }}"
					));
				}

				if Program_String(Program, "artifact")
					!= Build_Artifact_Relative
				{
					Problems.push(format!(
						"test-program-rest-build: {Label}: artifact must be \
						 `{Build_Artifact_Relative}`"
					));
				}

				if Program_String(Program, "certificate")
					!= Build_Certificate_Relative
				{
					Problems.push(format!(
						"test-program-rest-build: {Label}: certificate must be \
						 `{Build_Certificate_Relative}`"
					));
				}

				if Program_String(Program, "certificatePolicy") != "BuildOnly" {
					Problems.push(format!(
						"test-program-rest-build: {Label}: certificatePolicy \
						 must be `BuildOnly`"
					));
				}

				let Schemas = Program
					.get("schemas")
					.and_then(serde_json::Value::as_object);

				let Schemas_Ok = Schemas.is_some_and(|Schemas| {
					Schemas.get("artifact").and_then(serde_json::Value::as_u64)
						== Some(1)
						&& Schemas
							.get("manifest")
							.and_then(serde_json::Value::as_u64)
							== Some(2)
						&& Schemas
							.get("runtime")
							.and_then(serde_json::Value::as_u64)
							== Some(1)
						&& Schemas
							.get("certificate")
							.and_then(serde_json::Value::as_str)
							== Some("Land.Certificate/1")
				});

				if !Schemas_Ok {
					Problems.push(format!(
						"test-program-rest-build: {Label}: schemas must be \
						 artifact 1, manifest 2, runtime 1, certificate \
						 Land.Certificate/1"
					));
				}

				let Consumers = Program
					.get("consumers")
					.and_then(serde_json::Value::as_array);

				let Consumers_Ok = Consumers.is_some_and(|Items| {
					Items.iter().any(|Item| Item.as_str() == Some("Mountain"))
						&& Items
							.iter()
							.any(|Item| Item.as_str() == Some("Cocoon"))
				});

				if !Consumers_Ok {
					Problems.push(format!(
						"test-program-rest-build: {Label}: consumers must \
						 include Mountain and Cocoon"
					));
				}
			}

			if Element != "Rest" {
				let Consumes = Program
					.get("consumes")
					.and_then(serde_json::Value::as_object);

				let Consumes_Ok = Consumes.is_some_and(|Consumes| {
					Consumes.get("manifest").and_then(serde_json::Value::as_str)
						== Some("out/vs/land-test/manifest.json")
						&& Consumes
							.get("artifact")
							.and_then(serde_json::Value::as_str)
							== Some(Build_Artifact_Relative)
						&& Consumes
							.get("runtime")
							.and_then(serde_json::Value::as_str)
							== Some("test-runtime.json")
						&& Consumes
							.get("schema")
							.and_then(serde_json::Value::as_object)
							.is_some_and(|Schema| {
								Schema
									.get("manifest")
									.and_then(serde_json::Value::as_u64)
									== Some(2)
									&& Schema
										.get("artifact")
										.and_then(serde_json::Value::as_u64)
										== Some(1)
									&& Schema
										.get("runtime")
										.and_then(serde_json::Value::as_u64)
										== Some(1)
							})
				});

				if Consumes_Ok {
					Consumer = true;
				}
			}
		}

		if Element != "Rest" && !Consumer {
			Problems.push(format!(
				"test-program-consumer-missing: {Element} declares no program \
				 consuming `{Build_Artifact_Relative}` with manifest/runtime \
				 schemas 2/1/1"
			));
		}
	}

	if !Rest_Build_Found {
		Problems.push(format!(
			"test-program-rest-build-missing: no Rest program declares id \
			 `{Rest_Build_Program_ID}`"
		));
	}

	Total
}

/// Validate Maintain/Rest default roots and the default harness directory.
fn Check_Defaults(
	Root:&Path,

	Test_Axis:&str,

	Roots:&str,

	Problems:&mut Vec<String>,
) {
	let Maintain_Roots = Extract_Const_String(Test_Axis, "const DEFAULT_ROOTS");

	let Rest_Roots = Extract_Const_String(Roots, "pub const Const:&str");

	match (Maintain_Roots, Rest_Roots) {
		(Some(Maintain), Some(Rest))
			if Maintain == Rest && !Maintain.is_empty() => {},

		(Some(Maintain), Some(Rest)) => {
			Problems.push(format!(
				"default-roots-drift: Maintain DEFAULT_ROOTS `{Maintain}` != Rest \
			 Roots::Const `{Rest}`"
			))
		},

		(Maintain, Rest) => {
			Problems.push(format!(
				"default-roots-unreadable: could not read Maintain DEFAULT_ROOTS \
			 (found: {}) or Rest Roots::Const (found: {})",
				Maintain.is_some(),
				Rest.is_some()
			))
		},
	}

	match Extract_Const_String(Test_Axis, "const DEFAULT_HARNESS_REL") {
		Some(Relative) => {
			let Dir = Root.join("Element").join(&Relative);

			if !Dir.join("harness.html").is_file() {
				Problems.push(format!(
					"default-harness-drift: Maintain DEFAULT_HARNESS_REL \
					 `{Relative}` does not resolve to \
					 Element/{Relative}/harness.html"
				));
			}
		},

		None => {
			Problems.push(String::from(
				"default-harness-unreadable: could not read Maintain \
			 DEFAULT_HARNESS_REL",
			))
		},
	}
}

/// The upstream test-build contract domain.
pub struct Domain;

impl DerivationDomain for Domain {
	type Input = Input;

	type Output = Output;

	const ID:&'static str = Domain_ID;

	const VERSION:&'static str = Domain_Version;

	fn Fingerprint(Input:&Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		for Row in Digest_Rows(&Input.Root) {
			if Row.Kind == "Missing" || Row.SHA256.is_empty() {
				return Err(Error::Input(
					Self::ID,
					format!(
						"test-build contract input `{}` is missing or empty; \
						 restore it or update `Derivation::TestBuild::Inputs`",
						Row.Path
					),
				));
			}

			Fp.Text(&Row.Path);

			Fp.Text(&Row.Kind);

			Fp.Text(&Row.SHA256);

			Fp.U64(Row.Bytes);
		}

		Ok(Fp)
	}

	fn Derive(
		Input:&Self::Input,

		Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
		let Root = &Input.Root;

		let Harness_Source = Read_Text(Root, Harness_Manifest_Relative)?;

		let Roots_Source = Read_Text(Root, Roots_Source_Relative)?;

		let Axis_Source = Read_Text(Root, Test_Axis_Relative)?;

		let Package_Source = Read_Text(Root, Package_Relative)?;

		let Applicability_Source = Read_Text(Root, Applicability_Relative)?;

		let mut Problems:Vec<String> = Vec::new();

		let (Harness_Files, Harness_Vendor_Files) =
			Check_Harness(Root, &Harness_Source, &mut Problems);

		let (Test_Dev_Dependencies, Test_Scripts) =
			Check_Package(&Package_Source, &mut Problems);

		let (Applicability_Rules, Applicability_Titles) =
			Check_Applicability(&Applicability_Source, &mut Problems);

		Check_Defaults(Root, &Axis_Source, &Roots_Source, &mut Problems);

		let Test_Programs = Check_Test_Programs(Root, &mut Problems);

		Problems.sort();

		Problems.dedup();

		for Problem in &Problems {
			Context.Finding(
				Severity::Error,
				"test-build-contract",
				Problem.clone(),
				None,
			);
		}

		Ok(Output {
			Harness_Files,
			Harness_Vendor_Files,
			Test_Dev_Dependencies,
			Test_Scripts,
			Applicability_Rules,
			Applicability_Titles,
			Test_Programs,
			Problems,
		})
	}

	fn Provenance(
		Input:&Self::Input,

		Output:&Self::Output,

		Certificate:&mut Certificate,
	) {
		Stamp(&Input.Root, Output, Certificate);
	}

	fn Encode(Output:&Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes:&[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input:&Self::Input, Output:&Self::Output) -> Vec<Artifact> {
		match Certificate_Text(&Input.Root, Output) {
			Ok(Text) => {
				vec![Artifact::New(Input.Root.join(Certificate_Relative), Text)]
			},

			Err(_) => Vec::new(),
		}
	}
}

fn Problems_Without(Output:&Output, Prefixes:&[&str]) -> bool {
	Output.Problems.iter().all(|Problem| {
		!Prefixes.iter().any(|Prefix| Problem.starts_with(Prefix))
	})
}

/// Fill the canonical provenance fields of one test-build contract certificate.
pub fn Stamp(Root:&Path, Output:&Output, Certificate:&mut Certificate) {
	Certificate.Generator = Generator.to_string();

	Certificate.Regen = Regen_Command.to_string();

	Certificate.Policy = String::from("BuildOnly");

	Certificate.Inputs = Digest_Rows(Root);

	Certificate.Outputs = Vec::new();

	Certificate.Findings = Output
		.Problems
		.iter()
		.map(|Problem| {
			Finding::New(
				Domain_ID,
				Severity::Error,
				"test-build-contract",
				Problem.clone(),
				None,
			)
		})
		.collect();

	let Harness_Ok =
		Output.Harness_Files > 0 && Problems_Without(Output, &["harness-"]);

	let Dependencies_Ok = Problems_Without(
		Output,
		&[
			"package-json-",
			"test-dependency-",
			"test-script-",
			"test-lifecycle-",
		],
	);

	let Applicability_Ok = Problems_Without(Output, &["applicability-"]);

	let Defaults_Ok = Problems_Without(Output, &["default-"]);

	let Programs_Ok = Output.Test_Programs > 0
		&& Problems_Without(Output, &["test-program-"]);

	Certificate.Invariants = vec![
		Invariant {
			ID:String::from("ContractConsistent"),

			Ok:Output.Problems.is_empty(),

			Detail:format!(
				"problems={} harnessFiles={} testDevDependencies={} \
				 testScripts={} applicabilityRules={}",
				Output.Problems.len(),
				Output.Harness_Files,
				Output.Test_Dev_Dependencies,
				Output.Test_Scripts,
				Output.Applicability_Rules
			),
		},
		Invariant {
			ID:String::from("HarnessAssetsComplete"),

			Ok:Harness_Ok,

			Detail:format!(
				"staged={} vendor={} required={}",
				Output.Harness_Files,
				Output.Harness_Vendor_Files,
				REQUIRED_HARNESS.len()
			),
		},
		Invariant {
			ID:String::from("TestDependenciesPinned"),

			Ok:Dependencies_Ok,

			Detail:format!(
				"pinned={} required={} scripts={} requiredScripts={}",
				Output.Test_Dev_Dependencies,
				TEST_DEV_DEPENDENCIES.len(),
				Output.Test_Scripts,
				TEST_SCRIPTS.len()
			),
		},
		Invariant {
			ID:String::from("ApplicabilityOverlayValid"),

			Ok:Applicability_Ok,

			Detail:format!(
				"rules={} titles={} classes={}",
				Output.Applicability_Rules,
				Output.Applicability_Titles,
				APPLICABILITY_CLASSES.len()
			),
		},
		Invariant {
			ID:String::from("DefaultsAligned"),

			Ok:Defaults_Ok,

			Detail:String::from(
				"Maintain DEFAULT_ROOTS/DEFAULT_HARNESS_REL vs Rest \
				 Roots::Const/Harness default",
			),
		},
		Invariant {
			ID:String::from("TestProgramsDefaultOff"),

			Ok:Programs_Ok,

			Detail:format!(
				"programs={} schema={} restBuild={}",
				Output.Test_Programs,
				Test_Program_Schema,
				Rest_Build_Program_ID
			),
		},
	];

	let mut Metadata:BTreeMap<String, serde_json::Value> = BTreeMap::new();

	Metadata.insert(
		String::from("Evidence"),
		serde_json::json!("AuthoredContractSourcesOnly"),
	);

	Metadata.insert(
		String::from("BehaviouralSuitesExecuted"),
		serde_json::json!(false),
	);

	Metadata.insert(
		String::from("ApplicabilitySchema"),
		serde_json::json!(Applicability_Schema),
	);

	Metadata.insert(
		String::from("HarnessFiles"),
		serde_json::json!(Output.Harness_Files),
	);

	Metadata.insert(
		String::from("HarnessVendorFiles"),
		serde_json::json!(Output.Harness_Vendor_Files),
	);

	Metadata.insert(
		String::from("TestDevDependencies"),
		serde_json::json!(Output.Test_Dev_Dependencies),
	);

	Metadata.insert(
		String::from("TestScripts"),
		serde_json::json!(Output.Test_Scripts),
	);

	Metadata.insert(
		String::from("ApplicabilityRules"),
		serde_json::json!(Output.Applicability_Rules),
	);

	Metadata.insert(
		String::from("ApplicabilityTitles"),
		serde_json::json!(Output.Applicability_Titles),
	);

	Metadata.insert(
		String::from("TestPrograms"),
		serde_json::json!(Output.Test_Programs),
	);

	Metadata.insert(
		String::from("TestProgramSchema"),
		serde_json::json!(Test_Program_Schema),
	);

	Metadata
		.insert(String::from("Problems"), serde_json::json!(Output.Problems));

	Certificate.Metadata = Metadata;
}

/// Render the canonical `Land.Certificate/1` certificate for `Output` without
/// writing it.
///
/// # Errors
///
/// Returns a message when the input fingerprint or serialization fails.
pub fn Certificate_Text(Root:&Path, Output:&Output) -> Result<String, String> {
	let Input = Input { Root:Root.to_path_buf() };

	let Key = Machine::New()
		.Key_Of::<Domain>(&Input)
		.map_err(|Why| format!("test-build contract certificate key: {Why}"))?;

	let mut Certificate = Certificate {
		Schema:Hosted::Certificate::Schema.to_string(),

		Machine:Hosted::Derivation::MachineVersion.to_string(),

		Domain:Domain_ID.to_string(),

		Generator:String::new(),

		Version:Domain_Version.to_string(),

		Input:Key.clone(),

		Key,

		Dependencies:Vec::new(),

		Stages:Vec::new(),

		Inputs:Vec::new(),

		Outputs:Vec::new(),

		Findings:Vec::new(),

		Invariants:Vec::new(),

		Regen:String::new(),

		Policy:String::new(),

		Metadata:BTreeMap::new(),
	};

	Stamp(Root, Output, &mut Certificate);

	Hosted::Certificate::JSON(&Certificate)
		.map_err(|Why| format!("test-build contract certificate: {Why}"))
}
