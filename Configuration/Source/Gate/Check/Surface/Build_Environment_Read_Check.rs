//! # Gate::Check::Surface::Build_Environment_Read_Check: ratchet runtime reads of build/profile env keys and raw environment reads
//!
//! ## Contract
//!
//! - The one raw-environment-read ratchet owner. It owns two complementary
//!   ratchets over first-party sources:
//!   - the per-`(Path, Key)` exact `ALLOW` ratchet below for runtime reads of
//!     build/profile keys in authored Rust (`Fn`/`Check`; currently empty
//!     because every such read goes through `Hosted::Environment::Read`), and
//!   - the per-area total `BASELINE` ratchet (`Raw_Read_Scan`) for every raw
//!     Rust `env::var(`/`env::var_os(`/`env::vars(`/`env::vars_os(` and
//!     TypeScript `process.env` read outside `OWNER_FILES` and the marker-table
//!     `NON_READ_FILES`, one entry per `Element/<Name>` or `Substrate/<Name>`
//!     area with its recorded hit count and the reason the area is not migrated
//!     yet. A hit beyond the recorded count is a finding; a count below the
//!     baseline is a stale-baseline notice so the baseline is lowered.
//!     Shrinking the baseline is progress; migrating an area deletes its row.
//!     Do not add rows to hide new raw reads.
//!   `Validate::Check::Environment_Registry::Run` maps `Raw_Read_Scan` into
//!   its `ValidateModel::Report` rows; the scan, `OWNER_FILES`, token lists, ignore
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
//! - A Mountain read of one of these keys must go through its single owner:
//!   product identity (`Product*` product fields) through
//!   `ProductRouter::Identity` (generated `BuildInfo`/`ProductIdentity` plus
//!   the frozen product descriptor, with explicit runtime override
//!   precedence), tier capabilities (`Tier<Capability>`, `ProductFlavor`)
//!   through `Generated_FeatureCore::Runtime::Capability::Resolve` /
//!   `Flavor::Current`, build-only inputs (`Hosted::Environment::Registry`
//!   `Scope::Baked`, for example `MistDNS` and `TierCommandEventBroadcast`)
//!   through `LandFixTier::Baked.Resolve(Key)` (runtime override first for
//!   dev, then the `OUT_DIR/EnvironmentSnapshot.rs` baked snapshot of the
//!   resolved profile/overlay env bound through
//!   `Hosted::Environment::Baked::Snapshot`), or a compile-time const /
//!   `option_env!` baked by `Configuration/Build.rs`. A raw `std::env::var`
//!   ignores the resolved env whenever the packaged binary is launched
//!   without re-exporting the build variables.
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
//!   environment snapshot table is fresh for a given build (the build script owns
//!   regeneration and `cargo:rerun-if-env-changed` watching).
//! - The `BASELINE` scan is line-oriented (`Hosted::Boundary::Scan`), not an
//!   AST: a token inside a string literal on a code line is reported, and `//`
//!   inside a string literal truncates that line. Block comments are not
//!   stripped. Scanned roots are `Substrate` and `Element`; `Generated`,
//!   `Test`, `Target`, `node_modules`, `Documentation`, `dist`, `Fixtures`,
//!   `vendor`, `Harness` and `TestHarness` directories are skipped.
//!   Compile-time `env!`/`option_env!` and `import.meta.env` defines are not
//!   raw process reads and are not reported.
//! - Paths excluded by the root Cargo workspace (`[workspace] exclude`, for
//!   example retained research assets) are skipped by both scans.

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

	Common::Domain::Route::Environment::Route,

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
/// tightening this table. Empty: every runtime read of a build/profile key now
/// goes through `Hosted::Environment::Read`; a new raw read fails the ratchet.
pub const ALLOW:&[Row] = &[];

/// The only files allowed to read the process environment directly.
pub const OWNER_FILES:&[&str] = &[
	"Substrate/Hosted/Source/Environment/Read.rs",

	"Element/Common/TypeScript/Generated/EnvironmentRegistry.ts",

	"Element/Common/TypeScript/Generated/EnvironmentRegistry/Reader.ts",
];

/// Source files that name raw-read tokens as scanner markers or ratchet tables
/// without reading the process environment; skipped by the raw-read scan.
pub const NON_READ_FILES:&[&str] = &[
	"Element/Maintain/Configuration/Source/Gate/Check/Surface/Build_Environment_Read_Check.rs",

	"Substrate/Hosted/Source/Code/EnvKeys.rs",
];

/// Legacy raw-read areas, each paired with its recorded hit count and the
/// reason it is not yet migrated to `Hosted::Environment::Read`/generated
/// accessors.
pub const BASELINE:&[(&str, usize, &str)] = &[
	(
		"Element/Cocoon",

		6,

		"three NODE_ENV build-define fold reads in Telemetry await the define-pass owner; Smoke.mjs is a standalone Node script outside the generated projection graph; BundlePlan.ts keeps the literal process.env.NODE_ENV define key, which also appears once in its Rest-compiled Configuration/BundlePlan.js mirror; the other Configuration/** Rest-compiled mirrors were regenerated through Rest Compile",
	),

	(
		"Element/Rest",

		1,

		"Artifact/Server/Serve.ts is compiled to an embedded data:text/javascript server entry with no module graph for the generated @codeeditorland/common accessors; its InheritedEnvironment helper owns the single raw process.env read and every consumer calls it at use time",
	),

	(
		"Substrate/Fact",

		1,

		"proc-macro crate without a Hosted dependency; the CARGO_MANIFEST_DIR locate read stays ratcheted",
	),

	(
		"Substrate/Factory",

		1,

		"Lexeme proc-macro crate without a Hosted dependency; the CARGO_MANIFEST_DIR locate read stays ratcheted",
	),
];

/// Raw Rust process-environment read tokens for the per-area baseline scan.
const RUST_RAW_TOKENS:&[&str] =
	&["env::var(", "env::var_os(", "env::vars(", "env::vars_os("];

/// Raw TypeScript process-environment read token for the per-area baseline
/// scan.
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

	let Root = ::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Findings = Check(&Root);

	match Findings.is_empty() {
		true => Ok(()),

		false => {
			Err(format!(
				"build/profile env reads changed ({} finding(s)); route Mountain \
				 runtime reads through the ProductRouter identity owner, FeatureCore::Runtime \
				 capability query, LandFixTier::Baked.Resolve for build-only inputs, \
				 or a compile-time const, or add/remove a justified ALLOW row:\n{}",
				Findings.len(),

				Findings.join("\n")
			))
		},
	}
}

/// Pure scanner: returns the sorted findings for `Root` (empty means the tree
/// matches `ALLOW` exactly).
pub fn Check(Root:&std::path::Path) -> Vec<String> {

	Hosted::Scan::Cache::Bind(Root);

	let mut Actual:BBTreeMap<(String, String), Vec<usize>> = BBTreeMap::new();

	let Excluded = Hosted::Workspace::Exclude_List(Root);

	let Skip_File = |Name:&str| {
		matches!(Name, "build.rs" | "Build.rs" | "Tests.rs" | "Test.rs")
	};

	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions:&["rs"],

		Suffixes:&[],

		Skip_Directories:&[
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
		],

		Skip_Directory_Prefix:&[],

		Skip_File:Some(&Skip_File),

		Excluded:&Excluded,

		Root:Some(Root),

		Max_Bytes:None,

		Follow_Links:true,

		Refuse_Errors:false,
	};

	for Sub in ["Element", "Substrate"] {
		let At = Root.join(Sub);

		if !At.is_dir() {
			continue;
		}

		for Path in Hosted::Scan::Files::Fn(&At, &Options) {
			let Relative = Path
				.strip_prefix(Root)
				.ok()
				.and_then(|Each| Each.to_str())
				.map(|Each| Each.replace('\\', "/"))
				.unwrap_or_default();

			if Relative.contains("Mountain/Configuration/Build/")

				|| NON_READ_FILES.contains(&Relative.as_str())

			{
				continue;
			}

			let Parsed = Hosted::Scan::File::Parsed::<Vec<(String, Vec<usize>)>>(
				"environment-build-key-reads",

				&Path,

				|Text| {
					let mut Local:BBTreeMap<(String, String), Vec<usize>> =
						BBTreeMap::new();

					Scan(&Relative, Text, &mut Local);

					let mut Out:Vec<(String, Vec<usize>)> = Vec::new();

					for ((_, Key), Lines) in Local.iter() {
						Out.push((Key.clone(), Lines.clone()));
					}

					Out
				},
			);

			let Ok(Parsed) = Parsed else {
				continue;
			};

			for (Key, Lines) in Parsed.iter() {
				Actual.insert((Relative.clone(), Key.clone()), Lines.clone());
			}
		}
	}

	Compare(&Actual, ALLOW)
}

/// Compare one scanned `(Path, Key)` map against an allowlist table and return
/// the sorted findings.
fn Compare(
	Actual:&BBTreeMap<(String, String), Vec<usize>>,

	Allow:&[Row],
) -> Vec<String> {

	let mut Findings:Vec<String> = Vec::new();

	let mut Allowed:BBTreeMap<(String, String), (&'static str, usize)> =
		BBTreeMap::new();

	for Each in Allow {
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

	for ((Path, Key), Lines) in Actual {
		match Allowed.get(&(Path.clone(), Key.clone())) {
			Some((_, Expected)) if Lines.len() == *Expected => {},

			Some((_, Expected)) if Lines.len() > *Expected => {
				Findings.push(format!(
					"new runtime read of build/profile env `{Key}` at \
					 {Path}:{Lines:?} (ALLOW expects {Expected}); route through \
					 the ProductRouter identity owner / FeatureCore::Runtime capability query / \
					 LandFixTier::Baked.Resolve for build-only inputs / a compile-time \
					 const or add a justified ALLOW row"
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
					 {Path}:{Lines:?}; route through the ProductRouter identity owner / FeatureCore::Runtime capability query / \
					 LandFixTier::Baked.Resolve for build-only inputs / a compile-time \
					 const or add a justified ALLOW row"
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

// The build-key ratchet scan now walks through `Hosted::Scan::Files` in
// `Check`; no local recursive walker remains.

fn Scan(
	Relative:&str,

	Text:&str,

	Out:&mut BBTreeMap<(String, String), Vec<usize>>,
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

	Hosted::Scan::Cache::Bind(Root);

	let Walk_Options = Walk_Options {
		Extensions:Some(&[".rs", ".ts", ".tsx", ".js", ".mjs", ".cjs"]),

		Ignore_Directories:RAW_IGNORE_DIRS,

		Ignore_File:None,

		Max_Bytes:None,
	};

	let mut Counts:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Hits_By_Area:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	let mut Scanned:usize = 0;

	for Base in ["Substrate", "Element"] {
		for File in Walk(&Root.join(Base), &Walk_Options) {
			let Relative = Relative_To(Root, &File);

			if OWNER_FILES.contains(&Relative.as_str())

				|| NON_READ_FILES.contains(&Relative.as_str())

			{
				continue;
			}

			let Is_Rust =
				File.extension().and_then(|Each| Each.to_str()).unwrap_or("")

					== "rs";

			let Kind:&'static str = if Is_Rust {
				"environment-raw-read-rs"
			} else {
				"environment-raw-read-ts"
			};

			let Tokens:&[&str] =
				if Is_Rust { RUST_RAW_TOKENS } else { TS_RAW_TOKENS };

			let Hits = match Hosted::Scan::File::Parsed::<
				Vec<Hosted::Boundary::Scan::Hit>,

			>(Kind, &File, |Text| {
				Hosted::Boundary::Scan::Fn(Text, Tokens)
			}) {
				Ok(Hits) => Hits,

				Err(_) => continue,
			};

			Scanned += 1;

			if Hits.is_empty() {
				continue;
			}

			let Area =
				Relative.split('/').take(2).collect::<Vec<_>>().join("/");

			*Counts.entry(Area.clone()).or_insert(0) += Hits.len();

			let Bucket = Hits_By_Area.entry(Area).or_default();

			for Hit in Hits.iter() {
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
	use bbtree::unsync::{BBTreeMap, BBTreeSet};

	use super::{ALLOW, Check, Compare, Is_Build_Key, Row};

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
		let mut Seen = BBTreeSet::new();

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

	/// The comparison flags a stale allowlist row (recorded file absent), an
	/// unallowlisted read, a duplicate row and accepts an exact match.
	#[test]
	fn compare_flags_stale_and_duplicate_allow_rows() {
		let mut Actual:BBTreeMap<(String, String), Vec<usize>> =
			BBTreeMap::new();

		Actual.insert(
			(
				String::from("Element/Sample/Source/Read.rs"),

				String::from("ProductFlavor"),
			),

			vec![1usize],
		);

		let Stale = [Row {
			Path:"Element/Sample/Source/Gone.rs",

			Key:"ProductFlavor",

			Count:1,

			Reason:"test row",
		}];

		let Findings = Compare(&Actual, &Stale);

		assert!(
			Findings.iter().any(|Each| {
				Each.contains("stale ALLOW row")

					&& Each.contains("Element/Sample/Source/Gone.rs")

					&& Each.contains("found 0")
			}),

			"{Findings:?}"
		);

		assert!(
			Findings.iter().any(|Each| {
				Each.contains("unallowlisted runtime read")

					&& Each.contains("ProductFlavor")
			}),

			"{Findings:?}"
		);

		let Matching = [Row {
			Path:"Element/Sample/Source/Read.rs",

			Key:"ProductFlavor",

			Count:1,

			Reason:"test row",
		}];

		assert!(Compare(&Actual, &Matching).is_empty());

		let Duplicate = [
			Row {
				Path:"Element/Sample/Source/Read.rs",

				Key:"ProductFlavor",

				Count:1,

				Reason:"first row",
			},

			Row {
				Path:"Element/Sample/Source/Read.rs",

				Key:"ProductFlavor",

				Count:1,

				Reason:"second row",
			},
		];

		assert!(
			Compare(&Actual, &Duplicate)
				.iter()
				.any(|Each| Each.contains("duplicate ALLOW row"))
		);
	}

	/// The live tree matches the ratchet: no unallowlisted runtime read of a
	/// build/profile key, and no stale allowlist row.
	#[test]
	fn tree_matches_the_build_environment_read_ratchet() {
		let Root =
			std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Findings = Check(&Root);

		assert!(
			Findings.is_empty(),

			"build/profile env read ratchet findings:\n{}",

			Findings.join("\n")
		);
	}

	/// Mountain product identity and tier capabilities resolve through their
	/// single owners (`ProductRouter::Identity`, `Generated_FeatureCore::Runtime`)
	/// and build-only inputs through the baked snapshot (`LandFixTier::Baked.Resolve`),
	/// not a raw `env::var` that would ignore the resolved profile/overlay env in
	/// a packaged launch.
	#[test]
	fn mountain_profile_reads_use_the_generated_owners() {
		let Root =
			std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Source = Root.join("Element/Mountain/Configuration/Source");

		for (Relative, Needle) in [
			(
				"IPC/WindServiceHandlers/Shared/Product/ProductRouter/Identity.rs",

				"Generated_FeatureCore::Runtime::Flavor::Current()",
			),

			(
				"ProcessManagement/InitializationData/Sandbox/ConstructSandboxConfiguration.rs",

				"ProductRouter::Identity::Frozen(",
			),

			(
				"ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs",

				"ProductRouter::Identity::Resolve(",
			),

			(
				"IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs",

				"Generated_FeatureCore::Runtime::Capability::Resolve(\"IPC\")",
			),

			(
				"Binary/Main/Entry/Setup.rs",

				"Generated_FeatureCore::Runtime::Capability::Resolve(\"WebSocket\")",
			),

			("Binary/Main/Entry/Setup.rs", "LandFixTier::Baked.Resolve(\"MistDNS\")"),

			(
				"ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs",

				"Generated_FeatureCore::Runtime::Capability::Resolve(\"WebSocket\")",
			),

			(
				"Track/Effect/CreateEffectForRequest/Commands/CreateEffect.rs",

				"LandFixTier::Baked.Resolve(",
			),

			(
				"FeatureAvailability/Select.rs",

				"Generated_FeatureCore::Runtime::Flavor::Current()",
			),

			(
				"Binary/Host/DeepLink/Register/Schemes.rs",

				"ProductRouter::Identity::Resolve(\"urlProtocol\")",
			),

			(
				"Environment/Core/EnvironmentProvider/Identity/ResolveURIScheme.rs",

				"ProductRouter::Identity::Resolve(\"urlProtocol\")",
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
				Area == "Element/Cocoon" && *Actual == 0 && *Expected == 6
			}),

			"{:?}",

			Report.Below
		);

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use ::ValidateModel::Repository::{Relative_To, Walk, Walk_Options};
