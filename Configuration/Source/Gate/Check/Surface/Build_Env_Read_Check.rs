//! # Gate::Check::Surface::Build_Env_Read_Check: ratchet runtime reads of build/profile env keys
//!
//! ## Contract
//!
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
//!   excluded (see `SKIP_DIRS`, `SKIP_FILES` and the path filters in `Visit`).
//! - This check only ratchets reads; it does not prove the generated
//!   `Environment.rs` table is fresh for a given build (the build script owns
//!   regeneration and `cargo:rerun-if-env-changed` watching).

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

const SKIP_DIRS:&[&str] = &[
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

const SKIP_FILES:&[&str] = &["build.rs", "Build.rs", "Tests.rs", "Test.rs"];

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
			if !SKIP_DIRS.contains(&Name) {
				Visit(&Path, Root, Out);
			}

			continue;
		}

		if !Name.ends_with(".rs") || SKIP_FILES.contains(&Name) {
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

		let Line_Start =
			Text[..Start].rfind('\n').map(|Each| Each + 1).unwrap_or(0);

		let Line_End = Text[Start..]
			.find('\n')
			.map(|Each| Start + Each)
			.unwrap_or(Text.len());

		let Line = Text[Line_Start..Line_End].trim_start();

		if !Line.starts_with("//") && Is_Build_Key(Key) {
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
			let Text = std::fs::read_to_string(Source.join(Relative))
				.unwrap_or_else(|Cause| panic!("read {Relative}: {Cause}"));

			assert!(Text.contains(Needle), "{Relative} must contain {Needle}");
		}
	}
}
