//! # Gate::Check::Surface::Build_Env_Read_Check: ratchet runtime reads of build/profile env keys and raw environment reads
//!
//! ## Contract
//!
//! - The one raw-environment-read ratchet owner. It owns two complementary
//!   ratchets over first-party sources:
//!   - the per-`(Path, Key)` exact `ALLOW` ratchet below for runtime reads of
//!     build/profile keys in authored Rust (`Fn`/`Check`), and
//!   - the per-area total `BASELINE` ratchet (`Raw_Read_Scan`) for every raw
//!     Rust `env::var(`/`env::var_os(`/`env::vars(`/`env::vars_os(` and
//!     TypeScript `process.env` read outside `OWNER_FILES`, one entry per
//!     `Element/<Name>` or `Substrate/<Name>` area with its recorded hit count
//!     and the reason the area is not migrated yet. A hit beyond the recorded
//!     count is a finding; a count below the baseline is a stale-baseline
//!     notice so the baseline is lowered. Shrinking the baseline is progress;
//!     migrating an area deletes its row. Do not add rows to hide new raw
//!     reads.
//!   `Validate::Check::Environment_Registry::Run` maps `Raw_Read_Scan` into
//!   its `Validate::Report` rows; the scan, `OWNER_FILES`, token lists, ignore
//!   directories and `BASELINE` live here only.
//! - `Fn() -> Result<(), String>`: scans authored, non-test, non-generated Rust
//!   sources under `Element/*` and `Substrate/*` for runtime `env::var` /
//!   `env::var_os` reads of build/profile keys (`Product*`, `Tier*`, and the
//!   explicit `BUILD_KEYS` list) and fails when a read is not in `ALLOW` with
//!   its exact expected count and a justification, or when an allowlist row is
//!   stale (count changed or file gone).
//! - `Check(Root) -> Vec<String>`: the pure scanner behind `Fn`, returning
//!   sorted findings; empty means the tree matches the ratchet.
//! - `Is_Build_Key(Key) -> bool`: the one classification predicate: exact
//!   build/profile keys plus the `Tier*` (capability tiers) and `Product*`
//!   (product identity) families.
//! - A Mountain read of one of these keys must go through
//!   `LandFixTier::Resolve(Key)` (runtime override first for dev, then the
//!   generated `Configuration/Generated/Rest/Environment.rs` snapshot of the
//!   resolved profile/overlay env, then the caller's default) or a compile-time
//!   const / `option_env!` baked by `Configuration/Build.rs`. A raw
//!   `std::env::var` ignores the resolved env whenever the packaged binary is
//!   launched without re-exporting the build variables.
//! - Legitimate runtime CLI/configuration reads (Rest/Maintain build CLIs,
//!   secrets, HOME/PATH, server port/data dir, debug switches) stay runtime and
//!   are allowlisted per `(Path, Key)` with their count and reason; the ratchet
//!   fails in both directions so the allowlist cannot silently rot.
//!
//! ## Limits
//!
//! - Static literal-key scan only: `env::vars()` whole-env snapshots, keys held
//!   in a loop variable (for example Common's define resolver) and
//!   macro-generated calls are not matched here.
//! - Comments (`//` lines) are ignored; test modules/directories, generated
//!   trees, build scripts and the build-script exchange/harness crates are
//!   excluded (see the directory/file filters and path checks in `Visit`).
//! - This check only ratchets reads; it does not prove the generated
//!   `Environment.rs` table is fresh for a given build (the build script owns
//!   regeneration and `cargo:rerun-if-env-changed` watching).
//! - The `BASELINE` scan is line-oriented (`Hosted::Boundary::Scan`), not an
//!   AST: a token inside a string literal on a code line is reported, and `//`
//!   inside a string literal truncates that line. Block comments are not
//!   stripped. Scanned roots are `Substrate` and `Element`; `Generated`,
//!   `Test`, `Target`, `node_modules`, `Documentation`, `dist`, `Fixtures`,
//!   `vendor`, `Harness` and `TestHarness` directories are skipped. Compile-time
//!   `env!`/`option_env!` and `import.meta.env` defines are not raw process
//!   reads and are not reported.

/// Exact build/profile keys that are not covered by the `Tier*` / `Product*`
/// family prefixes.
pub const BUILD_KEYS:&[&str] = &[
	"Product",
	"Pack",
	"Profile",
	"Bundle",
	"Compiler",
	"Variant",
	"Lean",
	"NODE_ENV",
	"Trace",
	"Pipe",
	"Capture",
	"Emit",
	"Increment",
	"Clean",
	"Electron",
	"TauriDev",
	"LandBundleMode",
	"LandRoute",
	"LandTree",
	"LandPreset",
	"LandTrustAllPermissions",
	"LandServerPort",
	"LandServerDataDir",
	"LandRemoteURL",
	"LandDevURL",
	"LandTestMode",
	"LandTestRoots",
	"LandTestHarness",
	"RestPayloadDir",
	"LAND_REVISION",
	"LAND_STORE",
	"LAND_STORE_LEGACY",
	"LAND_REST_BUNDLE_REQUEST",
	"LAND_REACTOR_BUILD",
	"LAND_QUERY_MODE",
	"LAND_VINE_STREAMING",
	"LAND_MIST_WS_TIMEOUT_MS",
	"TAURI_ENV_DEBUG",
	"ConsoleTelemetry",
	"MistDNS",
	"Spawn",
	"WatchIgnore",
	"Require",
	"Pick",
	"Render",
	"Smoke",
	"Disable",
	"DisableUIFixes",
	"__DEV__",
	"__TRACK_DISPOSABLES__",
	"__INCREMENT__",
	"LAND_BUILD_TRACE",
	"LAND_BUILD_IDENTITY",
];

/// One justified runtime read: `Path` relative to the Land root with `/`
/// separators, the literal env `Key`, the exact expected `Count` in that file,
/// and why the read must stay runtime.
pub struct Row {
	pub Path:&'static str,

	pub Key:&'static str,

	pub Count:usize,

	pub Reason:&'static str,
}

/// Every remaining runtime read of a build/profile key in authored runtime
/// sources, with its justification. The ratchet requires the actual count to
/// equal `Count` exactly: a new read fails, and removing a read requires
/// tightening this table.
pub const ALLOW:&[Row] = &[
	Row {
		Path:"Element/Maintain/Configuration/Source/Build/Contract/Fact/Legacy.rs",

		Key:"LAND_STORE_LEGACY",

		Count:1,

		Reason:"Maintain build-time legacy-store toggle; the build driver supplies the resolved env per invocation.",
	},
	Row {
		Path:"Element/Maintain/Configuration/Source/Build/Transaction/Bundle/Cache/Run.rs",

		Key:"LAND_REACTOR_BUILD",

		Count:1,

		Reason:"Build-lane toggle read while Maintain runs a build; not a shipped-binary decision.",
	},
	Row {
		Path:"Element/Maintain/Configuration/Source/Build/Transaction/Frontend/Run.rs",

		Key:"LAND_REACTOR_BUILD",

		Count:1,

		Reason:"Build-lane toggle read while Maintain runs a build; not a shipped-binary decision.",
	},
	Row {
		Path:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Pipeline/Run.rs",

		Key:"LAND_REACTOR_BUILD",

		Count:1,

		Reason:"Build-script pipeline toggle for the current build invocation.",
	},
	Row {
		Path:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Registry/SettleRegistries/Reactor.rs",

		Key:"LAND_REACTOR_BUILD",

		Count:1,

		Reason:"Build-script registry settle toggle for the current build invocation.",
	},
	Row {
		Path:"Element/Maintain/Configuration/Source/Knowledge/Pages/Fn.rs",

		Key:"Increment",

		Count:1,

		Reason:"Maintain CLI reads the caller's Increment override per invocation (Rest Watch passes its tree digest).",
	},
	Row {
		Path:"Element/Maintain/Configuration/Source/Knowledge/Pages/Fn.rs",

		Key:"ProductFlavor",

		Count:1,

		Reason:"Maintain CLI receives the resolved ProductFlavor from the build driver per invocation; one Maintain binary serves every variant.",
	},
	Row {
		Path:"Element/Maintain/Configuration/Source/Script/Build/Clean.rs",

		Key:"Clean",

		Count:1,

		Reason:"Maintain build-script runtime flag for the current build invocation.",
	},
	Row {
		Path:"Element/Maintain/Configuration/Source/Script/Build/Marker.rs",

		Key:"Electron",

		Count:1,

		Reason:"Maintain build-script runtime flag for the current build invocation.",
	},
	Row {
		Path:"Element/Mist/Configuration/Source/Function/Enabled.rs",

		Key:"MistDNS",

		Count:1,

		Reason:"Mist library runtime override first, compile-time option_env! fallback second; Mountain bridges the baked value into the runtime env before starting DNS.",
	},
	Row {
		Path:"Element/Mist/Configuration/Source/WebSocket/Timeout.rs",

		Key:"LAND_MIST_WS_TIMEOUT_MS",

		Count:1,

		Reason:"Documented per-call runtime override for the WebSocket request deadline.",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/Binary/Build/Builder/WindowBuild/Trust_All_Permissions.rs",

		Key:"LandTrustAllPermissions",

		Count:1,

		Reason:"Runtime dev/test switch for window permission grants; not a build-profile fact.",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/Binary/Host/DebugREPL/Forms/Gates.rs",

		Key:"LandRoute",

		Count:1,

		Reason:"DebugREPL runtime gate override; diagnostics only.",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs",

		Key:"Bundle",

		Count:1,

		Reason:"Diagnostic [LandFix:Profile] startup banner deliberately reads the launcher's runtime env; baking it fingerprinted Mountain for a log line.",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs",

		Key:"Compiler",

		Count:1,

		Reason:"Diagnostic [LandFix:Profile] startup banner deliberately reads the launcher's runtime env; baking it fingerprinted Mountain for a log line.",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs",

		Key:"Pack",

		Count:1,

		Reason:"Diagnostic [LandFix:Profile] startup banner deliberately reads the launcher's runtime env; baking it split artifact reuse between Pack variants.",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs",

		Key:"Profile",

		Count:1,

		Reason:"Diagnostic [LandFix:Profile] startup banner deliberately reads the launcher's runtime env; baking it fingerprinted Mountain for a log line.",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/Binary/Main/Entry/Setup.rs",

		Key:"MistDNS",

		Count:1,

		Reason:"Presence check that exposes the baked MistDNS value to the Mist library's runtime override; not a decision read.",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/Binary/Service/AirStart/Start.rs",

		Key:"Spawn",

		Count:1,

		Reason:"Runtime test switch (Spawn=0|false disables sidecar spawn).",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/Environment/Workspace/FileWatcherIgnore/IgnoreSegments.rs",

		Key:"WatchIgnore",

		Count:1,

		Reason:"Runtime file-watcher ignore configuration.",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Lifecycle/InitializeCocoon.rs",

		Key:"Spawn",

		Count:1,

		Reason:"Runtime test switch (Spawn=0 returns the empty-state envelope).",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/ProcessManagement/NodeResolver/Probe/TryOverride.rs",

		Key:"Pick",

		Count:1,

		Reason:"Runtime Node executable override path.",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/ProcessManagement/NodeResolver/Support/CheckMinMajor.rs",

		Key:"Require",

		Count:1,

		Reason:"Runtime minimum Node major requirement.",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/ProcessManagement/ServerManagement/Endpoint/DataDir.rs",

		Key:"LandServerDataDir",

		Count:1,

		Reason:"Documented runtime deployment override for the server data directory.",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/ProcessManagement/ServerManagement/Endpoint/Port.rs",

		Key:"LandServerPort",

		Count:1,

		Reason:"Documented runtime deployment override for the server port.",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/Route/URL/Dev_URL.rs",

		Key:"LandDevURL",

		Count:1,

		Reason:"Runtime dev-server URL override.",
	},
	Row {
		Path:"Element/Mountain/Configuration/Source/Route/URL/Remote_URL.rs",

		Key:"LandRemoteURL",

		Count:1,

		Reason:"Runtime remote server URL override.",
	},
	Row {
		Path:"Element/Rest/Configuration/Build/Cache.rs",

		Key:"LAND_REACTOR_BUILD",

		Count:1,

		Reason:"Rest build-time cache-lane toggle; Rest is invoked as the build tool.",
	},
	Row {
		Path:"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Fn.rs",

		Key:"Variant",

		Count:1,

		Reason:"Rest CLI build-watch flag supplied per invocation.",
	},
	Row {
		Path:"Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Pipeline/Owner/Classify.rs",

		Key:"TauriDev",

		Count:1,

		Reason:"Rest CLI build flag supplied per invocation.",
	},
	Row {
		Path:"Element/Rest/Configuration/Source/CLI/Run/Build/WorkbenchBundle/Fn.rs",

		Key:"LAND_REST_BUNDLE_REQUEST",

		Count:1,

		Reason:"Rest CLI bundle-request flag supplied per invocation.",
	},
	Row {
		Path:"Element/Rest/Configuration/Source/CLI/Run/Inspect/Model.rs",

		Key:"LAND_REVISION",

		Count:1,

		Reason:"Rest CLI revision override supplied per invocation.",
	},
	Row {
		Path:"Element/Rest/Configuration/Source/CLI/Run/Service/Server/Model.rs",

		Key:"LAND_REVISION",

		Count:1,

		Reason:"Rest CLI revision override supplied per invocation.",
	},
	Row {
		Path:"Element/Rest/Configuration/Source/CLI/Run/Service/Server/Publish.rs",

		Key:"Product",

		Count:1,

		Reason:"Rest CLI product mode supplied per invocation.",
	},
	Row {
		Path:"Element/Rest/Configuration/Source/CLI/Run/Service/Store.rs",

		Key:"LAND_STORE",

		Count:1,

		Reason:"Rest CLI store path supplied per invocation.",
	},
	Row {
		Path:"Element/Rest/Configuration/Source/Define/Variant.rs",

		Key:"ProductFlavor",

		Count:1,

		Reason:"Rest build CLI resolves the variant per invocation; one Rest binary serves every variant and tests mutate ProductFlavor.",
	},
	Row {
		Path:"Element/Rest/Configuration/Source/Model/Fact/Legacy.rs",

		Key:"LAND_STORE_LEGACY",

		Count:1,

		Reason:"Rest CLI legacy-store switch supplied per invocation.",
	},
	Row {
		Path:"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Live/Live_Dir.rs",

		Key:"RestPayloadDir",

		Count:1,

		Reason:"Documented live-payload override read per call; tests mutate RestPayloadDir.",
	},
	Row {
		Path:"Element/Rest/Configuration/Source/Server/Gate/Product.rs",

		Key:"Product",

		Count:1,

		Reason:"Rest server product mode supplied per invocation.",
	},
	Row {
		Path:"Element/Rest/Configuration/Source/Server/Product/Fn.rs",

		Key:"LandBundleMode",

		Count:1,

		Reason:"Rest server bundle mode supplied per invocation.",
	},
	Row {
		Path:"Element/Rest/Configuration/Source/Server/Run/Fn.rs",

		Key:"Lean",

		Count:1,

		Reason:"Rest server build flag supplied per invocation.",
	},
	Row {
		Path:"Element/Rest/Configuration/Source/Server/Run/Fn.rs",

		Key:"ProductFlavor",

		Count:1,

		Reason:"Rest server build CLI resolves the variant per invocation (producer lock digest).",
	},
	Row {
		Path:"Element/SideCar/Configuration/Source/CLI/Serve/Run/Support/Directory/Tree.rs",

		Key:"LandTree",

		Count:1,

		Reason:"SideCar CLI runtime tree path.",
	},
	Row {
		Path:"Element/Vine/Configuration/Source/Client/Dispatch/StreamingEnabled.rs",

		Key:"LAND_VINE_STREAMING",

		Count:1,

		Reason:"Process-stable once-per-process runtime feature override (cached in OnceLock); the multiplexer opens at connect time.",
	},
	Row {
		Path:"Substrate/Compositional/Source/Environment/Root/Is_Production.rs",

		Key:"NODE_ENV",

		Count:1,

		Reason:"Build-script helper reading the calling crate's build environment.",
	},
	Row {
		Path:"Substrate/Compositional/Source/Environment/Root/Is_Production.rs",

		Key:"Profile",

		Count:1,

		Reason:"Build-script helper reading the calling crate's build environment.",
	},
	Row {
		Path:"Substrate/Console/Source/DevLog/Filter/EnabledTags.rs",

		Key:"Trace",

		Count:1,

		Reason:"Runtime debug log tag filter.",
	},
	Row {
		Path:"Substrate/Console/Source/Telemetry/Control/Config/Resolve_Endpoint.rs",

		Key:"Pipe",

		Count:1,

		Reason:"Runtime OTLP endpoint configuration.",
	},
	Row {
		Path:"Substrate/Console/Source/Telemetry/Control/Switch/Enabled.rs",

		Key:"ConsoleTelemetry",

		Count:1,

		Reason:"Latched once into the telemetry switch; runtime telemetry toggle.",
	},
	Row {
		Path:"Substrate/Eliminate/Source/Stage/Emit/Cache.rs",

		Key:"LAND_REACTOR_BUILD",

		Count:1,

		Reason:"Build-time emit-cache lane toggle.",
	},
];

/// The only files allowed to read the process environment directly.
pub const OWNER_FILES:&[&str] = &[
	"Substrate/Hosted/Source/Environment/Read.rs",
	"Element/Common/TypeScript/Generated/EnvironmentRegistry.ts",
];

/// Legacy raw-read areas, each paired with its recorded hit count and the
/// reason it is not yet migrated to `Hosted::Environment::Read`/generated
/// accessors.
pub const BASELINE:&[(&str, usize, &str)] = &[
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

/// Raw Rust process-environment read tokens for the per-area baseline scan.
const RUST_RAW_TOKENS:&[&str] =
	&["env::var(", "env::var_os(", "env::vars(", "env::vars_os("];

/// Raw TypeScript process-environment read token for the per-area baseline scan.
const TS_RAW_TOKENS:&[&str] = &["process.env"];

/// Directory names never descended into while scanning source roots for the
/// per-area raw-read baseline.
const RAW_IGNORE_DIRS:&[&str] = &[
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

/// Whether `Key` is a build/profile key whose runtime read must be baked or
/// allowlisted.
pub fn Is_Build_Key(Key:&str) -> bool {
	BUILD_KEYS.contains(&Key)
		|| Key.starts_with("Tier")
		|| Key.starts_with("Product")
}

/// Run the ratchet against the Land tree found from the current working
/// directory.
pub fn Fn() -> Result<(), String> {
	let Root =
		crate::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Findings = Check(&Root);

	match Findings.is_empty() {
		true => Ok(()),

		false => {
			Err(format!(
				"build/profile env reads changed ({} finding(s)); route Mountain \
				 runtime reads through LandFixTier::Resolve or a compile-time \
				 const, or add/remove a justified ALLOW row:\n{}",
				Findings.len(),
				Findings.join("\n")
			))
		},
	}
}

/// Pure scanner: returns the sorted findings for `Root` (empty means the tree
/// matches `ALLOW` exactly).
pub fn Check(Root:&std::path::Path) -> Vec<String> {
	let mut Actual:std::collections::BTreeMap<(String, String), Vec<usize>> =
		std::collections::BTreeMap::new();

	for Sub in ["Element", "Substrate"] {
		let At = Root.join(Sub);

		if At.is_dir() {
			Visit(&At, Root, &mut Actual);
		}
	}

	let mut Findings:Vec<String> = Vec::new();

	let mut Allowed:std::collections::BTreeMap<
		(String, String),
		(&'static str, usize),
	> = std::collections::BTreeMap::new();

	for Each in ALLOW {
		if Allowed
			.insert(
				(Each.Path.to_string(), Each.Key.to_string()),
				(Each.Reason, Each.Count),
			)
			.is_some()
		{
			Findings.push(format!(
				"duplicate ALLOW row {} {}",
				Each.Path, Each.Key
			));
		}
	}

	for ((Path, Key), Lines) in &Actual {
		match Allowed.get(&(Path.clone(), Key.clone())) {
			Some((_, Expected)) if Lines.len() == *Expected => {},

			Some((_, Expected)) if Lines.len() > *Expected => {
				Findings.push(format!(
					"new runtime read of build/profile env `{Key}` at \
					 {Path}:{Lines:?} (ALLOW expects {Expected}); route through \
					 LandFixTier::Resolve / a compile-time const or add a \
					 justified ALLOW row"
				));
			},

			Some((_, Expected)) => {
				Findings.push(format!(
					"stale ALLOW row for `{Key}` at {Path}: expected {Expected}, \
					 found {}; tighten the allowlist",
					Lines.len()
				));
			},

			None => {
				Findings.push(format!(
					"unallowlisted runtime read of build/profile env `{Key}` at \
					 {Path}:{Lines:?}; route through LandFixTier::Resolve / a \
					 compile-time const or add a justified ALLOW row"
				));
			},
		}
	}

	for ((Path, Key), (Reason, Expected)) in &Allowed {
		if !Actual.contains_key(&(Path.clone(), Key.clone())) {
			Findings.push(format!(
				"stale ALLOW row for `{Key}` at {Path}: expected {Expected}, \
				 found 0 ({Reason}); tighten the allowlist"
			));
		}
	}

	Findings.sort();

	Findings
}

fn Visit(
	At:&std::path::Path,

	Root:&std::path::Path,

	Out:&mut std::collections::BTreeMap<(String, String), Vec<usize>>,
) {
	let Ok(Entries) = std::fs::read_dir(At) else {
		return;
	};

	let mut Paths:Vec<std::path::PathBuf> =
		Entries.flatten().map(|Each| Each.path()).collect();

	Paths.sort();

	for Path in Paths {
		let Name =
			Path.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

		if Path.is_dir() {
			if !{
				let Eliminated:&[&str] = &[
					"Target",
					"node_modules",
					".git",
					"Generated",
					"Test",
					"Tests",
					"Dependency",
					"Harness",
					"Intake",
					".turbo",
					".cargo",
				];

				Eliminated
			}
			.contains(&Name)
			{
				Visit(&Path, Root, Out);
			}

			continue;
		}

		if !Name.ends_with(".rs") || {
			let Eliminated:&[&str] =
				&["build.rs", "Build.rs", "Tests.rs", "Test.rs"];

			Eliminated
		}
		.contains(&Name)
		{
			continue;
		}

		let Relative = Path
			.strip_prefix(Root)
			.ok()
			.and_then(|Each| Each.to_str())
			.map(|Each| Each.replace('\\', "/"))
			.unwrap_or_default();

		// Build-script helpers (not the runtime) and this scanner's own
		// literal table are not runtime reads.
		if Relative.contains("Mountain/Configuration/Build/")
			|| Relative
				== "Element/Maintain/Configuration/Source/Gate/Check/Surface/\
				    Build_Env_Read_Check.rs"
		{
			continue;
		}

		let Ok(Text) = std::fs::read_to_string(&Path) else {
			continue;
		};

		Scan(&Relative, &Text, Out);
	}
}

fn Scan(
	Relative:&str,

	Text:&str,

	Out:&mut std::collections::BTreeMap<(String, String), Vec<usize>>,
) {
	let Bytes = Text.as_bytes();

	let Needle = b"env::var";

	let mut From = 0usize;

	while let Some(At) = Find(&Bytes[From..], Needle) {
		let Start = From + At;

		let mut Index = Start + Needle.len();

		if Bytes.get(Index..Index + 3) == Some(&b"_os"[..]) {
			Index += 3;
		}

		while Index < Bytes.len() && Bytes[Index].is_ascii_whitespace() {
			Index += 1;
		}

		if Bytes.get(Index) != Some(&b'(') {
			From = Start + Needle.len();

			continue;
		}

		Index += 1;

		while Index < Bytes.len() && Bytes[Index].is_ascii_whitespace() {
			Index += 1;
		}

		if Bytes.get(Index) != Some(&b'"') {
			From = Start + Needle.len();

			continue;
		}

		let Key_Start = Index + 1;

		let mut End = Key_Start;

		while End < Bytes.len() && Bytes[End] != b'"' {
			End += 1;
		}

		if End >= Bytes.len() {
			break;
		}

		let Key = &Text[Key_Start..End];

		if !Text[Text[..Start].rfind('\n').map(|Each| Each + 1).unwrap_or(0)
			..Text[Start..]
				.find('\n')
				.map(|Each| Start + Each)
				.unwrap_or(Text.len())]
			.trim_start()
			.starts_with("//")
			&& Is_Build_Key(Key)
		{
			let Line_Number = Text[..Start].matches('\n').count() + 1;

			Out.entry((Relative.to_string(), Key.to_string()))
				.or_default()
				.push(Line_Number);
		}

		From = End;
	}
}

/// First occurrence of `Needle` in `Haystack`.
fn Find(Haystack:&[u8], Needle:&[u8]) -> Option<usize> {
	Haystack.windows(Needle.len()).position(|Each| Each == Needle)
}

/// Result of the per-area all-raw-read baseline scan.
pub struct Raw_Read_Report {
	/// Source files scanned under `Substrate` and `Element`.
	pub Scanned:usize,

	/// New raw-read hits beyond the recorded per-area baseline, each already
	/// carrying the file, line, token and migration guidance.
	pub New_Hits:Vec<String>,

	/// Areas whose actual count is below the recorded baseline as
	/// `(Area, Actual, Expected)`.
	pub Below:Vec<(String, usize, usize)>,

	/// Raw reads remaining in ratcheted areas.
	pub Total:usize,

	/// Areas that still have at least one raw read.
	pub Active:usize,
}

/// Scan every first-party Rust/TypeScript source for raw environment reads and
/// compare per-area counts against `BASELINE`.
pub fn Raw_Read_Scan(Root:&std::path::Path) -> Raw_Read_Report {
	let Walk_Options = Walk_Options {
		Extensions:Some(&[".rs", ".ts", ".tsx", ".js", ".mjs", ".cjs"]),

		Ignore_Dirs:RAW_IGNORE_DIRS,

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
			let Relative = Relative_To(Root, &File);

			if OWNER_FILES.contains(&Relative.as_str()) {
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
					RUST_RAW_TOKENS
				} else {
					TS_RAW_TOKENS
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
		let Recorded = BASELINE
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

	let mut Total:usize = 0;

	let mut Active:usize = 0;

	let mut Below:Vec<(String, usize, usize)> = Vec::new();

	for (Area, Expected, _) in BASELINE {
		let Actual = Counts.get(*Area).copied().unwrap_or(0);

		Total += Actual;

		if Actual > 0 {
			Active += 1;
		}

		if Actual < *Expected {
			Below.push(((*Area).to_string(), Actual, *Expected));
		}
	}

	Raw_Read_Report { Scanned, New_Hits, Below, Total, Active }
}

#[cfg(test)]
mod Test {
	use super::{ALLOW, Check, Is_Build_Key};

	/// The classification covers the tier, product and explicit build-flag
	/// families but leaves genuine runtime configuration (HOME, PATH, tuning
	/// knobs, secrets) out of the ratchet.
	#[test]
	fn build_keys_are_classified() {
		for Key in [
			"ProductFlavor",
			"TierWebSocket",
			"TierCommandEventBroadcast",
			"TierIPC",
			"LandBundleMode",
			"MistDNS",
			"NODE_ENV",
			"Product",
		] {
			assert!(Is_Build_Key(Key), "{Key} must be a build/profile key");
		}

		for Key in [
			"HOME",
			"PATH",
			"APPDATA",
			"RUST_LOG",
			"LAND_RUNTIME_WORKERS",
			"LAND_ASSET_CACHE_MAX_BYTES",
			"LAND_WINDOWS_CERTIFICATE_PASSWORD",
			"MountainWebSocketSecret",
		] {
			assert!(!Is_Build_Key(Key), "{Key} is runtime configuration");
		}
	}

	/// The allowlist has no duplicate `(Path, Key)` rows and every row carries
	/// a non-empty justification.
	#[test]
	fn allowlist_rows_are_unique_and_justified() {
		let mut Seen = std::collections::BTreeSet::new();

		for Row in ALLOW {
			assert!(
				Seen.insert((Row.Path, Row.Key)),
				"duplicate ALLOW row {} {}",
				Row.Path,
				Row.Key
			);

			assert!(
				Row.Count > 0 && !Row.Reason.trim().is_empty(),
				"ALLOW row {} {} needs a count and a reason",
				Row.Path,
				Row.Key
			);
		}
	}

	/// The live tree matches the ratchet: no unallowlisted runtime read of a
	/// build/profile key, and no stale allowlist row.
	#[test]
	fn tree_matches_the_build_env_read_ratchet() {
		let Root =
			std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Findings = Check(&Root);

		assert!(
			Findings.is_empty(),
			"build/profile env read ratchet findings:\n{}",
			Findings.join("\n")
		);
	}

	/// Mountain's product/tier decisions are resolved through the generated
	/// Environment table (`LandFixTier::Resolve`), not a raw `env::var` that
	/// would ignore the resolved profile/overlay env in a packaged launch.
	#[test]
	fn mountain_profile_reads_use_the_resolved_environment() {
		let Root =
			std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Source = Root.join("Element/Mountain/Configuration/Source");

		for (Relative, Needle) in [
			(
				"IPC/WindServiceHandlers/Shared/Product/ProductRouter/Frozen_Identity.rs",
				"LandFixTier::Resolve(\"ProductFlavor\")",
			),
			(
				"ProcessManagement/InitializationData/Sandbox/ConstructSandboxConfiguration.rs",
				"LandFixTier::Resolve(\"ProductFlavor\")",
			),
			(
				"IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs",
				"LandFixTier::Resolve(\"TierIPC\")",
			),
			(
				"Binary/Main/Entry/Setup.rs",
				"LandFixTier::Resolve(\"TierWebSocket\")",
			),
			("Binary/Main/Entry/Setup.rs", "LandFixTier::Resolve(\"MistDNS\")"),
			(
				"ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs",
				"LandFixTier::Resolve(\"TierWebSocket\")",
			),
			(
				"Track/Effect/CreateEffectForRequest/Commands/CreateEffect.rs",
				"LandFixTier::Resolve(",
			),
		] {
			assert!(
				std::fs::read_to_string(Source.join(Relative))
					.unwrap_or_else(|Cause| panic!("read {Relative}: {Cause}"))
					.contains(Needle),
				"{Relative} must contain {Needle}"
			);
		}
	}

	/// Synthetic negative control for the per-area baseline: a raw read in an
	/// area without a recorded baseline is a new hit; a zero-read area is
	/// reported below its recorded baseline.
	#[test]
	fn area_baseline_flags_new_raw_reads_and_below_baseline_areas() {
		let Root = std::env::temp_dir().join(format!(
			"land-raw-read-area-baseline-{}",
			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		let Source = Root.join("Element/NewArea/Source/Sample.ts");

		std::fs::create_dir_all(Source.parent().unwrap()).unwrap();

		std::fs::write(&Source, "export const Read = process.env.LAND_NEW;\n")
			.unwrap();

		let Report = super::Raw_Read_Scan(&Root);

		assert!(
			Report.New_Hits.iter().any(|Each| {
				Each.contains("Element/NewArea/Source/Sample.ts:1")
					&& Each.contains("process.env")
			}),
			"{:?}",
			Report.New_Hits
		);

		assert!(
			Report.Below.iter().any(|(Area, Actual, Expected)| {
				Area == "Element/Cocoon" && *Actual == 0 && *Expected == 36
			}),
			"{:?}",
			Report.Below
		);

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use crate::Validate::Repository::{Relative_To, Walk, Walk_Options};
