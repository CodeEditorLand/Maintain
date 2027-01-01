//! # ToolsCore::BuildConfig: Land's Cargo and Tauri build configuration invariants
//!
//! ## Contract
//!
//! - `.cargo/config.toml` owns no `[profile.release]` table and no `lto`
//!   setting (Cargo config profile keys would silently override the manifest).
//! - `.cargo/config.toml` bounds `[build] jobs` to an explicit positive worker
//!   count (memory-aware bounded parallelism; never unbounded auto-detection
//!   and never an oversized hardcode), keeps `target-dir = "Target"` and keeps
//!   `[profile.dev.package."*"] incremental = false`.
//! - `.cargo/config.toml` is the one profile owner for the workspace: the root
//!   config declares the hot-crate `[profile.dev.package.<hot>]` tables and no
//!   Element keeps its own `.cargo/config.toml` profile table. Cargo reads
//!   config from the working directory upward, so a per-Element table changed
//!   the opt-level of a shared crate by invocation directory and split the
//!   shared `Target` into duplicate artifacts.
//! - `Store` and `Tabular` declare no optional feature split and no member
//!   enables features on them, so Store, Rest, Maintain, Exchange and Mountain
//!   link one Store/Tabular artifact per profile.
//! - Root `.cargo/config.toml` MUST equal the `TemplateCore` CargoConfig
//!   projection: `Element/Maintain/TemplateCore/Source/CargoConfig/Head.toml`
//!   followed by `Tail.toml`. Drift such as `[build] jobs` or `[env]
//!   MAINTAIN_WORKERS` values is refused statically; regenerate with `cargo run
//!   -q -p Maintain -- Template`.
//! - The command binaries keep their dependency boundaries: `Store`, `Tabular`,
//!   `Exchange` and `Rest` never depend on a higher Element crate, and
//!   `Maintain`'s documented `Rest` edge stays the single upward edge.
//! - Build-script and emitter sources watch only existing semantic inputs:
//!   plain `Watch`/`Watch_Exact` and unguarded raw `cargo:rerun-if-changed`
//!   prints are refused in build scripts/emitters (they must use
//!   `Watch_Existing` or a guarded existing-path helper), `.git/index` is never
//!   watched, and no `Watch_Existing` literal names an over-broad
//!   metadata/documentation/test/generated/platform directory.
//! - `Identity` inventory filters package-root entries to semantic inputs
//!   (`Semantic_Entry`) and snapshots only those entries (`In_Inventory`), so
//!   documentation, tests and generated trees are neither watched nor hashed.
//! - Workspace boundary invariants: member manifests declare no `[profile]` or
//!   `[workspace]` table (the workspace manifest owns profiles and there is one
//!   workspace); Substrate crates never depend on Element crates; no member
//!   depends on the top-level `Maintain` consumer (leaf crates never depend on
//!   their parent); and the normal/build dependency graph is acyclic.
//! - Workspace graph completeness: every discovered crate manifest under
//!   `Element/` and `Substrate/` (honouring `[workspace] exclude` and nested
//!   workspaces) is listed in `[workspace] members` and every member has a
//!   manifest; every member `workspace = true` dependency key resolves in
//!   `[workspace.dependencies]`; every internal `[workspace.dependencies]` path
//!   entry points at a current member and is referenced by at least one member
//!   (no orphan leaf crates, missing keys or stale internal entries).
//! - Semantic cache identity invariants: stage/generator/cache key sources
//!   never put `CARGO_PKG_VERSION`, file modification time (`.modified()`),
//!   file size (`file_size()`/`Meta.len`) or `rerun-if-changed` watches into an
//!   identity, and carry explicit semantic schema/generator tags
//!   (`land.stage-cache-producer/1`, `land.regenerate-checkpoint/1`,
//!   `land-bundle-cache-key/1`, `Stage_Digests`, `Identity_From_Digests`).
//!   `Hosted::Derivation::Incremental` is excluded by design: it is an opt-in
//!   metadata-validated content-digest fast path with `verify`/`off` trust
//!   modes, not a stage/generator key.
//! - Cache layout invariants: every shared cache family resolves its root and
//!   limits through `Hosted::Cache::Layout` (`Kind`, `Directory`/`Resolve`,
//!   `Limits`, `Knob`); no cache owner repeats a family directory literal, a
//!   family environment prefix, `Limits::From_Env` or `Shared::Root` outside
//!   the Layout/Shared owners. Documented exceptions:
//!   `Hosted::Derivation::Incremental` intentionally uses the OS temp root
//!   (`LAND_DERIVER_CACHE_DIR`), the Registry Reactor keeps its legacy
//!   `LAND_REACTOR_REGISTRY_*` knob adapter, and the rustdoc per-Element
//!   `Documentation/Rust/debug/doc-cache` root stays inside its Element's
//!   dedicated rustdoc tree while its limits still resolve through
//!   `Layout::Limits(Kind::Stage)`.
//! - Identity revision and dependency identity are package-scoped:
//!   `Snapshot::Digest` seals `Snapshot.Tree` only (Reference/Commit are
//!   provenance), `Snapshot::Read` builds the semantic package tree, and
//!   `Dependency` seals the package's resolved lockfile closure
//!   (`land.identity.dependency-closure/1`).
//! - `Cargo.toml` `[profile.release]` keeps `lto = false`, `codegen-units = 1`,
//!   `panic = "abort"` and `strip = true`.
//! - Maintain's Tauri `--config` override blanks `build.beforeBuildCommand`,
//!   the Execute stage still runs the one Sky `prepublishOnly --filter=
//!   @codeeditorland/sky --force` build before the Tauri CLI, and the tracked
//!   `tauri.conf.json` still declares a non-empty hook Maintain overrides.
//! - `Check(Root) -> ValidateModel::Report::Report` (registered as
//!   `build-config`).
//!
//! ## Limits
//!
//! - Reads TOML with `toml` and JSON with `serde_json`; writes nothing and
//!   needs no cargo/Node build.
//!
//! Because: these invariants are easy to break silently and expensive to
//! discover in a full matrix rebuild.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

/// The Cargo config path.
const CARGO_CONFIG: &str = ".cargo/config.toml";

/// The TemplateCore CargoConfig head source path.
const CARGO_CONFIG_HEAD: &str =
	"Element/Maintain/TemplateCore/Source/CargoConfig/Head.toml";

/// The TemplateCore CargoConfig tail source path.
const CARGO_CONFIG_TAIL: &str =
	"Element/Maintain/TemplateCore/Source/CargoConfig/Tail.toml";

/// The workspace manifest path.
const MANIFEST: &str = "Cargo.toml";

/// The tracked Tauri config path.
const TAURI_CONFIG: &str = crate::TauriConfig::BASE;

/// The Maintain Tauri config override source.
const OVERRIDE: &str = crate::TauriConfig::OVERRIDE_SOURCE;

/// The Maintain Execute stage source.
const EXECUTE: &str = crate::TauriConfig::EXECUTE_SOURCE;

/// Check the build configuration invariants and return the shared report.
///
/// Registered as `build-config` by `Validate::Registry`.
pub fn Check(Root: &Path) -> ::ValidateModel::Report::Report {

	use ::ValidateModel::Report::Report;

	let mut Report = Report::New("build-config");

	let CargoConfigText =
		match Hosted::Scan::File::Text(&Root.join(CARGO_CONFIG)) {
			Ok(Text) => Text,

			Err(Cause) => {
				Report.Error("readable .cargo/config.toml", &Cause.to_string());

				return Report;
			},
		};

	let ManifestText = match Hosted::Scan::File::Text(&Root.join(MANIFEST)) {
		Ok(Text) => Text,

		Err(Cause) => {
			Report.Error("readable Cargo.toml", &Cause.to_string());

			return Report;
		},
	};

	let CargoConfig: toml::Value = match toml::from_str(&CargoConfigText) {
		Ok(Value) => Value,

		Err(Cause) => {
			Report.Error("parse .cargo/config.toml", &Cause.to_string());

			return Report;
		},
	};

	let Manifest: toml::Value = match toml::from_str(&ManifestText) {
		Ok(Value) => Value,

		Err(Cause) => {
			Report.Error("parse Cargo.toml", &Cause.to_string());

			return Report;
		},
	};

	// ---- 1. Cargo config owns no release profile ----
	Report.Check(
		".cargo/config.toml defines no [profile.release] table",

		CargoConfig
			.get("profile")
			.and_then(|Each| Each.get("release"))
			.is_none(),

		"config profile keys override Cargo.toml; keep [profile.release] in the manifest only",
	);

	Report.Check(
		".cargo/config.toml defines no lto setting",

		!ContainsKey(&CargoConfig, "lto"),

		"lto must be decided in the manifest's [profile.release]",
	);

	let Build = CargoConfig.get("build");

	Report.Check(
		".cargo/config.toml bounds [build] jobs to an explicit positive worker count",

		Build
			.and_then(|Each| Each.get("jobs"))
			.and_then(|Each| Each.as_integer())
			.is_some_and(|Jobs| Jobs >= 1),

		"set an explicit bounded jobs value (or CARGO_BUILD_JOBS) so builds stay memory-aware and never oversubscribe the host",
	);

	Report.Check(
		".cargo/config.toml keeps target-dir = \"Target\"",

		Build
			.and_then(|Each| Each.get("target-dir"))
			.and_then(|Each| Each.as_str())
			== Some("Target"),

		"",
	);

	Report.Check(
		".cargo/config.toml keeps dev dependencies non-incremental",

		CargoConfig
		.get("profile")
		.and_then(|Each| Each.get("dev"))
		.and_then(|Each| Each.get("package"))
		.and_then(|Each| Each.get("*"))
		.and_then(|Each| Each.get("incremental"))
		.and_then(|Each| Each.as_bool()) == Some(false),

		"per-crate incremental state for third-party dependencies is the disk blow-up",
	);

	// ---- 1b. One workspace dev profile, one Store feature identity and the
	// binary dependency boundaries ----
	let Workspace_Members = Hosted::Workspace::Parse(&Manifest)
		.map(|Each| Each.Members)
		.unwrap_or_default();

	let Element_Configs_List = Element_Configs(Root, &Workspace_Members);

	Report.Check(
		"no Element owns a .cargo/config.toml profile table",

		Element_Configs_List.is_empty(),

		&format!(
			"the root config owns every [profile.dev.package.*] table; found {}",

			Element_Configs_List.join(", ")
		),
	);

	Report.Check(
		"root .cargo/config.toml owns the workspace hot-crate dev tables",

		!Hot_Packages(&CargoConfig).is_empty(),

		"declare the workspace hot set in the root config so every cargo invocation resolves the same unit fingerprints",
	);

	let Cargo_Projection_List = Cargo_Config_Projection_Violations(Root);

	Report.Check(
		"root .cargo/config.toml matches the TemplateCore CargoConfig Head/Tail owner",

		Cargo_Projection_List.is_empty(),

		&format!("{}", Cargo_Projection_List.join("; ")),
	);

	let Feature_Split_List = Feature_Split(Root, &Workspace_Members);

	Report.Check(
		"Store and Tabular declare no optional feature split",

		Feature_Split_List.is_empty(),

		&format!(
			"Store and Tabular compile once per profile for every binary; split found in: {}",

			Feature_Split_List.join("; ")
		),
	);

	let Boundary_List = Boundary_Violations(Root, &Workspace_Members);

	Report.Check(
		"binary crates keep the documented dependency boundaries",

		Boundary_List.is_empty(),

		&format!("{}", Boundary_List.join("; ")),
	);

	// ---- 1c. Mountain build script uses only the leaf composition ----
	let Mountain_Build_List = Mountain_Build_Dependencies(Root);

	Report.Check(
		"Mountain [build-dependencies] exclude Maintain and Rest",

		!Mountain_Build_List
			.iter()
			.any(|Each| Each == "Maintain" || Each == "Rest"),

		&format!(
			"Mountain build script must depend on the MountainComposition leaf, not Maintain/Rest; found: {}",

			Mountain_Build_List.join(", ")
		),
	);

	Report.Check(
		"Mountain [build-dependencies] use the MountainComposition leaf",

		Mountain_Build_List.iter().any(|Each| Each == "MountainComposition"),

		"declare MountainComposition in Element/Mountain [build-dependencies]",
	);

	let Mountain_Packages =
		Manifest_Dependency_Packages(Root, "Element/Mountain");

	Report.Check(
		"Mountain has no Maintain dependency",

		!Mountain_Packages.iter().any(|Each| Each == "Maintain"),

		&format!(
			"Mountain manifests must not depend on Maintain; found: {}",

			Mountain_Packages.join(", ")
		),
	);

	let Composition_Packages =
		Manifest_Dependency_Packages(Root, "Element/Mountain/Composition");

	Report.Check(
		"MountainComposition has no Maintain or Rest dependency",

		!Composition_Packages
			.iter()
			.any(|Each| Each == "Maintain" || Each == "Rest"),

		&format!(
			"MountainComposition must stay a leaf below Maintain/Rest; found: {}",

			Composition_Packages.join(", ")
		),
	);

	const Mountain_Build_Allowed: &[&str] = &[
		"Hosted",

		"MountainComposition",

		"Syntactic",

		"serde",

		"serde_json",

		"tauri-build",
	];

	let Outside: Vec<&str> = Mountain_Build_List
		.iter()
		.map(String::as_str)
		.filter(|Each| !Mountain_Build_Allowed.contains(Each))
		.collect();

	Report.Check(
		"Mountain [build-dependencies] stay within the leaf build closure",

		Outside.is_empty(),

		&format!(
			"unexpected Mountain build-dependency: {}",

			Outside.join(", ")
		),
	);

	let Watch_List = Build_Script_Watch_Violations(Root, &Workspace_Members);

	Report.Check(
		"build scripts and emitters watch only existing semantic inputs through Watch_Existing",

		Watch_List.is_empty(),

		&format!("{}", Watch_List.join("; ")),
	);

	let (Identity_Filtered, Identity_Detail) = Identity_Inventory_Guard(Root);

	Report.Check(
		"Identity inventory filters semantic entries and existing references",

		Identity_Filtered,

		&Identity_Detail,
	);

	let Workspace_Boundary_List =
		Workspace_Boundary_Violations(Root, &Workspace_Members);

	Report.Check(
		"workspace dependency, feature and profile boundaries hold",

		Workspace_Boundary_List.is_empty(),

		&format!("{}", Workspace_Boundary_List.join("; ")),
	);

	let Workspace_Graph_List =
		Workspace_Graph_Violations(Root, &Workspace_Members);

	Report.Check(
		"workspace members and internal dependency entries are complete",

		Workspace_Graph_List.is_empty(),

		&format!("{}", Workspace_Graph_List.join("; ")),
	);

	let Cache_List = Cache_Identity_Violations(Root);

	Report.Check(
		"stage, generator and cache keys use semantic identities only",

		Cache_List.is_empty(),

		&format!("{}", Cache_List.join("; ")),
	);

	let Cache_Layout_List = Cache_Layout_Violations(Root);

	Report.Check(
		"cache families resolve roots, limits and knobs through Hosted::Cache::Layout",

		Cache_Layout_List.is_empty(),

		&format!("{}", Cache_Layout_List.join("; ")),
	);

	let (Identity_Scoped, Identity_Scoped_Detail) = Identity_Scoped_Guard(Root);

	Report.Check(
		"Identity revision and dependency identity are package-scoped",

		Identity_Scoped,

		&Identity_Scoped_Detail,
	);

	// ---- 2. Manifest keeps the documented release profile ----
	let Release = Manifest.get("profile").and_then(|Each| Each.get("release"));

	let ReleaseBool = |Key: &str| -> Option<bool> {
		Release.and_then(|Each| Each.get(Key)).and_then(|Each| Each.as_bool())
	};

	let ReleaseInteger = |Key: &str| -> Option<i64> {
		Release
			.and_then(|Each| Each.get(Key))
			.and_then(|Each| Each.as_integer())
	};

	Report.Check(
		"Cargo.toml [profile.release] keeps lto = false (rustc thin_lto ICE workaround)",

		ReleaseBool("lto") == Some(false),

		"re-enable only with a toolchain that passes the release link and update this check",
	);

	Report.Check(
		"Cargo.toml [profile.release] keeps codegen-units = 1",

		ReleaseInteger("codegen-units") == Some(1),

		"",
	);

	Report.Check(
		"Cargo.toml [profile.release] keeps panic = \"abort\"",

		Release
			.and_then(|Each| Each.get("panic"))
			.and_then(|Each| Each.as_str())
			== Some("abort"),

		"",
	);

	Report.Check(
		"Cargo.toml [profile.release] keeps strip = true",

		ReleaseBool("strip") == Some(true),

		"",
	);

	// ---- 3. Tauri beforeBuildCommand is not run twice ----
	let OverridePath = Root.join(OVERRIDE);

	let TauriConfigPath = Root.join(TAURI_CONFIG);

	Report.Check(
		"Maintain TauriConfigOverride.rs exists",

		OverridePath.exists(),

		"",
	);

	Report.Check("Maintain Execute.rs exists", Root.join(EXECUTE).exists(), "");

	Report.Check(
		"Mountain tauri.conf.json exists",

		TauriConfigPath.exists(),

		"",
	);

	let Configs = crate::TauriConfig::Configs::Read(Root);

	let OverrideText = Configs.Override.clone().unwrap_or_default();

	let ExecuteText = Configs.Execute.clone().unwrap_or_default();

	let BlankCall = Hosted::Regex::Compile::Fn(
		r"Blank_Before_Build\s*\(\s*&mut\s+Config\s*\)",
	)
	.expect("blank call regex is valid");

	let BlankAssignment = Hosted::Regex::Compile::Fn(
		r#"Config\["build"\]\["beforeBuildCommand"\]\s*=\s*serde_json::json!\(""\)"#,
	)
	.expect("blank assignment regex is valid");

	Report.Check(
		"Maintain's Tauri override blanks build.beforeBuildCommand",

		BlankCall.is_match(&OverrideText)
			&& BlankAssignment.is_match(&OverrideText),

		"tauri-cli skips an empty HookCommand; without it the Sky turbo build runs twice per Tauri profile",
	);

	Report.Check(
		"Maintain's Execute stage still builds Sky pages before the Tauri CLI",

		Hosted::Regex::Compile::Fn(
		r#"(?s)"run".{0,80}"prepublishOnly".{0,120}"--filter=@codeeditorland/sky""#,
	)
	.expect("sky build regex is valid").is_match(&ExecuteText)
			&& ExecuteText.contains("Frontend::Run::Fn"),

		"blanking beforeBuildCommand is only safe while Maintain owns the one Sky build",
	);

	Report.Check(
		"tauri.conf.json still declares the tracked beforeBuildCommand Maintain overrides",

		Configs
		.BeforeBuildCommand()
		.map(|Each| !Each.trim().is_empty())
		.unwrap_or(false),

		"if the tracked hook is removed, delete the override and this check together",
	);

	Report
}

/// Workspace member directories that still carry their own
/// `.cargo/config.toml`.
fn Element_Configs(Root: &Path, Members: &[String]) -> Vec<String> {

	let mut Out = Vec::new();

	for Member in Members {
		if Root.join(Member).join(".cargo/config.toml").is_file() {
			Out.push(format!("{Member}/.cargo/config.toml"));
		}
	}

	Out
}

/// `[profile.dev.package.<hot>]` keys in the root Cargo config other than `*`.
fn Hot_Packages(CargoConfig: &toml::Value) -> Vec<String> {

	let mut Out: Vec<String> = CargoConfig
		.get("profile")
		.and_then(|Each| Each.get("dev"))
		.and_then(|Each| Each.get("package"))
		.and_then(|Each| Each.as_table())
		.map(|Packages| {
			Packages
				.keys()
				.filter(|Each| Each.as_str() != "*")
				.cloned()
				.collect()
		})
		.unwrap_or_default();

	Out.sort();

	Out
}

/// One member manifest parsed as TOML.
fn Member_Manifest(Root: &Path, Member: &str) -> Option<toml::Value> {

	let Text =
		Hosted::Scan::File::Text(&Root.join(Member).join("Cargo.toml")).ok()?;

	toml::from_str(&Text).ok()
}

/// The package name a member manifest declares.
fn Package_Name(Manifest: &toml::Value) -> Option<String> {

	Manifest
		.get("package")
		.and_then(|Each| Each.get("name"))
		.and_then(|Each| Each.as_str())
		.map(String::from)
}

/// Every dependency entry of one manifest across the normal, build, dev and
/// target-specific tables: `(key, value)`.
fn Dependencies(Manifest: &toml::Value) -> Vec<(String, toml::Value)> {

	let mut Out: Vec<(String, toml::Value)> = Vec::new();

	let mut Collect = |Container: &toml::Value| {
		for Table in ["dependencies", "build-dependencies", "dev-dependencies"]
		{
			if let Some(Entries) =
				Container.get(Table).and_then(|Each| Each.as_table())

			{
				for (Key, Value) in Entries {
					Out.push((Key.clone(), Value.clone()));
				}
			}
		}
	};

	Collect(Manifest);

	if let Some(Targets) =
		Manifest.get("target").and_then(|Each| Each.as_table())

	{
		for Target in Targets.values() {
			Collect(Target);
		}
	}

	Out
}

/// The package a dependency entry names (its `package` rename or its key).
fn Dependency_Package<'a>(Key: &'a str, Value: &'a toml::Value) -> &'a str {

	Value.get("package").and_then(|Each| Each.as_str()).unwrap_or(Key)
}

/// The `[build-dependencies]` keys of Element/Mountain's manifest.
fn Mountain_Build_Dependencies(Root: &Path) -> Vec<String> {

	let Some(Manifest) = Member_Manifest(Root, "Element/Mountain") else {
		return Vec::new();
	};

	let mut Out: Vec<String> = Manifest
		.get("build-dependencies")
		.and_then(|Each| Each.as_table())
		.map(|Table| Table.keys().cloned().collect())
		.unwrap_or_default();

	Out.sort();

	Out
}

/// Every dependency package name across the manifest's dependency tables.
fn Manifest_Dependency_Packages(Root: &Path, Member: &str) -> Vec<String> {

	let Some(Manifest) = Member_Manifest(Root, Member) else {
		return Vec::new();
	};

	let mut Out: Vec<String> = Dependencies(&Manifest)
		.into_iter()
		.map(|(Key, Value)| Dependency_Package(&Key, &Value).to_string())
		.collect();

	Out.sort();

	Out.dedup();

	Out
}

/// Members that enable a feature on Store/Tabular, depend on them optionally,
/// or declare optional features on Store/Tabular themselves.
fn Feature_Split(Root: &Path, Members: &[String]) -> Vec<String> {

	let mut Out: Vec<String> = Vec::new();

	for Member in Members {
		let Some(Manifest) = Member_Manifest(Root, Member) else {
			continue;
		};

		let Name = Package_Name(&Manifest).unwrap_or_default();

		if Name == "Store" || Name == "Tabular" {
			if let Some(Features) =
				Manifest.get("features").and_then(|Each| Each.as_table())

			{
				for Key in Features.keys() {
					if Key.as_str() != "default" {
						Out.push(format!(
							"{Member} declares optional feature `{Key}`"
						));
					}
				}
			}
		}

		for (Key, Value) in Dependencies(&Manifest) {
			let Package = Dependency_Package(&Key, &Value);

			if Package != "Store" && Package != "Tabular" {
				continue;
			}

			if Value.get("optional").and_then(|Each| Each.as_bool())

				== Some(true)

			{
				Out.push(format!("{Member} depends on {Package} optionally"));
			}

			if let Some(Features) =
				Value.get("features").and_then(|Each| Each.as_array())

			{
				if !Features.is_empty() {
					Out.push(format!("{Member} enables {Package} features"));
				}
			}
		}
	}

	Out
}

/// Direct dependency boundary violations between the command-binary crates.
fn Boundary_Violations(Root: &Path, Members: &[String]) -> Vec<String> {

	const RULES: &[(&str, &[&str])] = &[
		(
			"Store",

			&[
				"Rest", "Maintain", "Exchange", "Mountain", "Grove", "Air",

				"Echo", "Mist", "Vine", "Cache",
			],
		),

		(
			"Tabular",

			&[
				"Rest", "Maintain", "Exchange", "Mountain", "Grove", "Air",

				"Echo", "Mist", "Vine", "Cache",
			],
		),

		(
			"Exchange",

			&[
				"Rest", "Maintain", "Mountain", "Grove", "Air", "Echo", "Mist",

				"Vine", "Cache",
			],
		),

		(
			"Rest",

			&[
				"Maintain", "Exchange", "Mountain", "Grove", "Air", "Echo",

				"Mist", "Vine", "Cache",
			],
		),
	];

	let mut Out: Vec<String> = Vec::new();

	let mut Maintain_Rest = false;

	for Member in Members {
		let Some(Manifest) = Member_Manifest(Root, Member) else {
			continue;
		};

		let Some(Name) = Package_Name(&Manifest) else {
			continue;
		};

		for (Key, Value) in Dependencies(&Manifest) {
			let Package = Dependency_Package(&Key, &Value);

			if Name == "Maintain" && Package == "Rest" {
				Maintain_Rest = true;
			}

			if let Some((_, Forbidden)) =
				RULES.iter().find(|(Each, _)| *Each == Name.as_str())

			{
				if Forbidden.iter().any(|Each| *Each == Package) {
					Out.push(format!("{Name} must not depend on {Package}"));
				}
			}
		}
	}

	if !Maintain_Rest {
		Out.push(String::from(
			"Maintain must keep its Rest dependency (the documented rebuild edge)",
		));
	}

	Out
}

/// Package-root directories whose watches are over-broad metadata,
/// documentation, test, generated/cache or platform payload trees and never
/// a semantic build input.
const EXCLUDED_WATCH_COMPONENTS: &[&str] = &[
	".cargo",

	".github",

	".idea",

	".inspections",

	".notes",

	".turbo",

	".vscode",

	"Binary",

	"Candidate",

	"Documentation",

	"Generated",

	"Model",

	"Proposal",

	"Target",

	"Temporary",

	"Test",

	"TypeScript",

	"gen",

	"node_modules",

	"target",

	"tests",
];

/// Emitter directories that run inside a build script and must obey the same
/// existing-path and semantic-watch rules as the build scripts themselves.
const WATCH_EMITTER_DIRECTORIES: &[&str] = &[
	"Substrate/Compositional/Source/Environment",

	"Substrate/Constructive/Source/Emit",

	"Substrate/Constructive/Source/Registry",

	"Substrate/Factory/Source/Build",
];

/// Collect every `.rs` file under `Directory` as a `/`-separated
/// Land-relative path.
fn Collect_Rust_Files(Directory: &Path, Out: &mut Vec<String>, Root: &Path) {

	let mut Paths: Vec<PathBuf> = Hosted::Walk::Entries::Fn(Directory);

	Paths.sort();

	for Path in Paths {
		if Path.is_dir() {
			Collect_Rust_Files(&Path, Out, Root);

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		if let Some(Relative) = Hosted::Path::Relative::Fn(Root, &Path) {
			Out.push(Relative);
		}
	}
}

/// Violations in one build-script or emitter source.
fn Watch_Source_Violations(Relative: &str, Text: &str, Out: &mut Vec<String>) {

	if Text.contains(".git/index") {
		Out.push(format!("{Relative}: watches .git/index"));
	}

	if Text.contains("Directives.Watch(")

		|| Text.contains("Directives.Watch_Exact(")

	{
		Out.push(format!(
			"{Relative}: uses plain Watch/Watch_Exact instead of Watch_Existing"
		));
	}

	if Text.contains("println!(\"cargo:rerun-if-changed=")

		&& !Text.contains(".exists()")

		&& !Relative.ends_with("Build/Discover.rs")

	{
		Out.push(format!(
			"{Relative}: prints an unguarded rerun-if-changed directive"
		));
	}

	for Line in Text.lines() {
		let Some(At) = Line.find("Watch_Existing(") else {
			continue;
		};

		let Rest = Line[At + "Watch_Existing(".len()..].trim_start();

		let Some(Literal) = Rest.strip_prefix('"') else {
			continue;
		};

		let Some(End) = Literal.find('"') else {
			continue;
		};

		let Path = &Literal[..End];

		let First = Path.split(['/', '\\']).next().unwrap_or("");

		// A relative-up or absolute path names an external input (the shared
		// store, a sibling crate); only a package-root component is over-broad.
		if First == ".." || First.is_empty() {
			continue;
		}

		if EXCLUDED_WATCH_COMPONENTS.contains(&First) {
			Out.push(format!(
				"{Relative}: Watch_Existing names over-broad `{First}` in `{Path}`"
			));
		}
	}
}

/// Scan every member build script, its `Configuration/Build` helpers, the
/// Mountain composition emitters and the shared build-script emitters for
/// absent-path or over-broad watches.
fn Build_Script_Watch_Violations(
	Root: &Path,

	Members: &[String],
) -> Vec<String> {

	let mut Files: Vec<String> = Vec::new();

	for Member in Members {
		let Some(Manifest) = Member_Manifest(Root, Member) else {
			continue;
		};

		let Build = Manifest
			.get("package")
			.and_then(|Each| Each.get("build"))
			.and_then(|Each| Each.as_str());

		let Relative = match Build {
			Some("false") => None,

			Some(Path) => Some(format!("{Member}/{Path}")),

			None => {
				let Default = format!("{Member}/build.rs");

				Root.join(&Default).is_file().then_some(Default)
			},
		};

		let Some(Build) = Relative else {
			continue;
		};

		if !Root.join(&Build).is_file() {
			continue;
		}

		Files.push(Build.clone());

		if let Some(Configuration) = Path::new(&Build).parent() {
			let Helpers = Root.join(Configuration).join("Build");

			Collect_Rust_Files(&Helpers, &mut Files, Root);
		}
	}

	for Directory in WATCH_EMITTER_DIRECTORIES {
		Collect_Rust_Files(&Root.join(Directory), &mut Files, Root);
	}

	Collect_Rust_Files(
		&Root.join("Element/Mountain/Composition/Configuration/Source"),

		&mut Files,

		Root,
	);

	Files.sort();

	Files.dedup();

	let mut Out: Vec<String> = Vec::new();

	for Relative in Files {
		if Relative.contains("/Test/")

			|| Relative.contains("/Tests/")

			|| Relative.ends_with("Tests.rs")

			|| Relative.ends_with("Test.rs")

		{
			continue;
		}

		let Ok(Text) = Hosted::Scan::File::Text(&Root.join(&Relative)) else {
			continue;
		};

		Watch_Source_Violations(&Relative, &Text, &mut Out);
	}

	Out
}

/// Static guard for the Identity semantic inventory filter: the inventory
/// must filter root entries and exclude `.git/index`, and the snapshot must
/// hash only the same semantic entries.
fn Identity_Inventory_Guard(Root: &Path) -> (bool, String) {

	let Read = Hosted::Scan::File::Text(
		&Root.join("Substrate/Identity/Source/Inventory/Read.rs"),
	)
	.ok()
	.map(|Text| Text.to_string())
	.unwrap_or_default();

	let Snapshot = Hosted::Scan::File::Text(
		&Root.join("Substrate/Identity/Source/Snapshot/Read.rs"),
	)
	.ok()
	.map(|Text| Text.to_string())
	.unwrap_or_default();

	let mut Missing: Vec<&str> = Vec::new();

	if !Read.contains("fn Semantic_Entry") {
		Missing.push("Inventory::Read Semantic_Entry");
	}

	if !Read.contains("EXCLUDED_DIRECTORIES") {
		Missing.push("Inventory::Read excluded directories");
	}

	if !Read.contains("\".git\"") {
		Missing.push("Inventory::Read .git exclusion");
	}

	if Read.contains("\"HEAD\", \"refs\", \"packed-refs\", \"index\"") {
		Missing.push("Inventory::Read must not record .git/index");
	}

	if !Snapshot.contains("fn In_Inventory") {
		Missing.push("Snapshot::Read semantic filter");
	}

	(
		Missing.is_empty(),

		match Missing.is_empty() {
			true => String::new(),

			false => format!("missing: {}", Missing.join(", ")),
		},
	)
}

/// Every dependency package a manifest names, optionally including
/// dev-dependencies, across the normal, build and target-specific tables.
fn Dependency_Packages(
	Manifest: &toml::Value,

	Include_Dev: bool,
) -> Vec<String> {

	let mut Out: Vec<String> = Vec::new();

	let mut Collect = |Container: &toml::Value| {
		let Tables: &[&str] = match Include_Dev {
			true => &["dependencies", "build-dependencies", "dev-dependencies"],

			false => &["dependencies", "build-dependencies"],
		};

		for Table in Tables {
			if let Some(Entries) =
				Container.get(Table).and_then(|Each| Each.as_table())

			{
				for (Key, Value) in Entries {
					Out.push(Dependency_Package(Key, Value).to_string());
				}
			}
		}
	};

	Collect(Manifest);

	if let Some(Targets) =
		Manifest.get("target").and_then(|Each| Each.as_table())

	{
		for Target in Targets.values() {
			Collect(Target);
		}
	}

	Out.sort();

	Out.dedup();

	Out
}

/// Workspace boundary violations: member profile/workspace tables, Substrate
/// to Element dependency inversion, dependencies on the top-level Maintain
/// consumer, and normal/build dependency cycles.
fn Workspace_Boundary_Violations(
	Root: &Path,

	Members: &[String],
) -> Vec<String> {

	let mut Names: Vec<(String, String)> = Vec::new();

	for Member in Members {
		if let Some(Manifest) = Member_Manifest(Root, Member) {
			if let Some(Name) = Package_Name(&Manifest) {
				Names.push((Name, Member.clone()));
			}
		}
	}

	let Directory = |Package: &str| -> Option<String> {
		Names
			.iter()
			.find(|(Name, _)| Name.as_str() == Package)
			.map(|(_, Member)| Member.clone())
	};

	let mut Out: Vec<String> = Vec::new();

	let mut Edges: Vec<(String, Vec<String>)> = Vec::new();

	for Member in Members {
		let Some(Manifest) = Member_Manifest(Root, Member) else {
			continue;
		};

		if Manifest.get("profile").is_some() {
			Out.push(format!(
				"{Member}: member manifest declares a [profile] table; profiles live only in the workspace manifest"
			));
		}

		if Manifest.get("workspace").is_some() {
			Out.push(format!("{Member}: nested [workspace] table is refused"));
		}

		let Some(Name) = Package_Name(&Manifest) else {
			continue;
		};

		let All = Dependency_Packages(&Manifest, true);

		for Dependency in &All {
			if let Some(Target) = Directory(Dependency) {
				if Member.starts_with("Substrate/")

					&& Target.starts_with("Element/")

				{
					Out.push(format!(
						"{Name} ({Member}): Substrate crate must not depend on Element crate {Dependency}"
					));
				}
			}

			if Dependency == "Maintain" && Name != "Maintain" {
				Out.push(format!(
					"{Name} ({Member}): must not depend on the top-level Maintain consumer"
				));
			}
		}

		Edges.push((Name, Dependency_Packages(&Manifest, false)));
	}

	fn Visit(
		Node: &str,

		Edges: &[(String, Vec<String>)],

		Color: &mut BBTreeMap<String, u8>,

		Stack: &mut Vec<String>,

		Out: &mut Vec<String>,
	) {
		Color.insert(Node.to_string(), 1);

		Stack.push(Node.to_string());

		if let Some((_, Deps)) =
			Edges.iter().find(|(Name, _)| Name.as_str() == Node)

		{
			for Dependency in Deps {
				if !Edges
					.iter()
					.any(|(Name, _)| Name.as_str() == Dependency.as_str())

				{
					continue;
				}

				match Color.get(Dependency).copied().unwrap_or(0) {
					0 => Visit(Dependency, Edges, Color, Stack, Out),

					1 => {
						let Start = Stack
							.iter()
							.position(|Each| Each == Dependency)
							.unwrap_or(0);

						let mut Path = Stack[Start..].to_vec();

						Path.push(Dependency.clone());

						Out.push(format!(
							"dependency cycle: {}",

							Path.join(" -> ")
						));
					},

					_ => {},
				}
			}
		}

		Stack.pop();

		Color.insert(Node.to_string(), 2);
	}

	let Names_List: Vec<String> =
		Edges.iter().map(|(Name, _)| Name.clone()).collect();

	let mut Color: BBTreeMap<String, u8> = BBTreeMap::new();

	let mut Stack: Vec<String> = Vec::new();

	for Name in Names_List {
		if Color.get(&Name).copied().unwrap_or(0) == 0 {
			Visit(&Name, &Edges, &mut Color, &mut Stack, &mut Out);
		}
	}

	Out
}

/// Strip line and block comments so contract prose does not trip token scans.
fn Code_Text(Text: &str) -> String {

	let Bytes = Text.as_bytes();

	let mut Out = String::with_capacity(Text.len());

	let mut At = 0usize;

	while At < Bytes.len() {
		if Bytes[At] == b'/' && At + 1 < Bytes.len() && Bytes[At + 1] == b'/' {
			while At < Bytes.len() && Bytes[At] != b'\n' {
				At += 1;
			}

			continue;
		}

		if Bytes[At] == b'/' && At + 1 < Bytes.len() && Bytes[At + 1] == b'*' {
			At += 2;

			while At + 1 < Bytes.len()

				&& !(Bytes[At] == b'*' && Bytes[At + 1] == b'/')

			{
				At += 1;
			}

			At = (At + 2).min(Bytes.len());

			continue;
		}

		let Ch = Text[At..].chars().next().unwrap_or(' ');

		Out.push(Ch);

		At += Ch.len_utf8();
	}

	Out
}

/// Forbidden non-semantic identity tokens in one cache/generator key source.
fn Cache_Source_Violations(Relative: &str, Text: &str) -> Vec<String> {

	let Code = Code_Text(Text);

	let mut Out: Vec<String> = Vec::new();

	for (Token, Reason) in [
		("CARGO_PKG_VERSION", "package version in cache identity"),

		(".modified()", "modification time in cache identity"),

		("file_size()", "file size in cache identity"),

		("rerun-if-changed", "build-script watch in cache identity"),

		("Directives.Watch", "build-script watch in cache identity"),
	] {
		if Code.contains(Token) {
			Out.push(format!("{Relative}: {Reason} (`{Token}`)"));
		}
	}

	// Stage::Cache uses Meta.len only for eviction byte accounting, never in a
	// key; every other key source must not read a file size for identity.
	if Relative != "Substrate/Hosted/Source/Stage/Cache.rs"
		&& Code.contains("Meta.len")

	{
		Out.push(format!(
			"{Relative}: file size in cache identity (`Meta.len`)"
		));
	}

	Out
}

/// Scan the stage/generator/cache key sources for non-semantic identity
/// tokens and require their explicit semantic schema/generator markers.
fn Cache_Identity_Violations(Root: &Path) -> Vec<String> {

	const KEY_SOURCES: &[(&str, &[&str])] = &[
		(
			"Substrate/Hosted/Source/Stage/Cache.rs",

			&["land.stage-cache-producer/1", "land.stage-cache-source/1"],
		),

		(
			"Element/Maintain/Configuration/Source/Regenerate/Checkpoint.rs",

			&["land.regenerate-checkpoint/1"],
		),

		("Element/Maintain/Configuration/Source/Regenerate/Stage.rs", &[]),

		(
			"Element/Maintain/Configuration/Source/Validate/Incremental.rs",

			&["Identity_From_Digests"],
		),

		(
			"Element/Maintain/Configuration/Source/Build/Pipeline.rs",

			&["Stage_Digests"],
		),

		(
			"Element/Maintain/Configuration/Source/Build/Transaction/Bundle/Cache/Fingerprint.rs",

			&["land-bundle-cache-key/1", "GENERATOR"],
		),

		(
			"Element/Maintain/Configuration/Source/Build/Transaction/Frontend/Fingerprint.rs",

			&[],
		),

		(
			"Element/Maintain/Configuration/Source/Build/Transaction/Frontend/Sky_Digest.rs",

			&[],
		),

		("Element/Maintain/Configuration/Source/Gate/Stage.rs", &[]),

		("Element/Maintain/Configuration/Source/Gate/Incremental.rs", &[]),

		("Element/Rest/Configuration/Source/Fact/Scan/Cache.rs", &[]),

		("Element/Rest/Configuration/Source/Fact/Scan/Cache/Key.rs", &[]),
	];

	let mut Out: Vec<String> = Vec::new();

	for &(Relative, Markers) in KEY_SOURCES {
		let Ok(Text) = Hosted::Scan::File::Text(&Root.join(Relative)) else {
			Out.push(format!("{Relative}: missing cache/generator key source"));

			continue;
		};

		Out.extend(Cache_Source_Violations(Relative, &Text));

		for &Marker in Markers {
			if !Text.contains(Marker) {
				Out.push(format!(
					"{Relative}: missing semantic identity marker `{Marker}`"
				));
			}
		}
	}

	Out
}

/// Duplicate cache layout literals or owner calls in one cache owner source.
fn Cache_Layout_Source_Violations(Relative: &str, Text: &str) -> Vec<String> {

	let Code = Code_Text(Text);

	let mut Out: Vec<String> = Vec::new();

	for Prefix in [
		"LAND_STAGE_CACHE",

		"LAND_REACTOR_EMIT_CACHE",

		"LAND_REACTOR_REST_CACHE",

		"LAND_REACTOR_FRONTEND_CACHE",

		"LAND_REACTOR_BUNDLE_CACHE",

		"LAND_SCAN_CACHE",

		"LAND_MOUNTAIN_SCRIPT_CACHE",
	] {
		let Token = format!("\"{Prefix}");

		if Code.contains(&Token) {
			Out.push(format!(
				"{Relative}: duplicated cache family prefix `{Prefix}` (use Hosted::Cache::Layout::Limits/Knob)"
			));
		}
	}

	for Directory in [
		"stage-cache",

		"emit-cache",

		"fact-cache",

		"rest-build-cache",

		"rest-test-compile",

		"frontend-cache",

		"bundle-cache",

		"registry-cache",

		"scan-cache",

		"land-build-reactor",
	] {
		let Token = format!("\"{Directory}\"");

		if Code.contains(&Token) {
			Out.push(format!(
				"{Relative}: duplicated cache directory literal `{Directory}` (use Hosted::Cache::Layout::Directory/Resolve)"
			));
		}
	}

	if Code.contains("Limits::From_Env(") {
		Out.push(format!(
			"{Relative}: direct Limits::From_Env call (use Hosted::Cache::Layout::Limits)"
		));
	}

	if Code.contains("Shared::Root(") {
		Out.push(format!(
			"{Relative}: direct Shared::Root call (use Hosted::Cache::Layout::Resolve)"
		));
	}

	Out
}

/// Static guard that every shared cache family resolves through
/// `Hosted::Cache::Layout` and no cache owner repeats a family root/policy
/// literal. Documented exceptions: `Hosted::Derivation::Incremental` uses the
/// OS temp root and the Registry Reactor keeps its legacy
/// `LAND_REACTOR_REGISTRY_*` knob adapter.
fn Cache_Layout_Violations(Root: &Path) -> Vec<String> {

	const LAYOUT: &str = "Substrate/Hosted/Source/Cache/Layout.rs";

	const LAYOUT_MARKERS: &[&str] = &[
		"pub enum Kind",

		"Kind::Stage",

		"Kind::Emit",

		"Kind::Fact",

		"Kind::Rest_Build",

		"Kind::Rest_Test_Compile",

		"Kind::Frontend",

		"Kind::Bundle",

		"Kind::Registry",

		"Kind::Scan",

		"Kind::Mountain_Script",

		"pub fn Limits(",

		"pub fn Knob(",

		"pub fn Directory(",

		"pub fn Resolve(",

		"pub fn All(",

		"\"stage-cache\"",

		"\"emit-cache\"",

		"\"fact-cache\"",

		"\"rest-build-cache\"",

		"\"rest-test-compile\"",

		"\"frontend-cache\"",

		"\"bundle-cache\"",

		"\"registry-cache\"",

		"\"scan-cache\"",

		"\"land-build-reactor\"",

		"LAND_STAGE_CACHE",

		"LAND_REACTOR_EMIT_CACHE",

		"LAND_REACTOR_REST_CACHE",

		"LAND_REACTOR_FRONTEND_CACHE",

		"LAND_REACTOR_BUNDLE_CACHE",

		"LAND_SCAN_CACHE",

		"LAND_MOUNTAIN_SCRIPT_CACHE",
	];

	const OWNERS: &[(&str, &[&str])] = &[
		(
			"Substrate/Hosted/Source/Stage/Cache.rs",

			&["Layout::Resolve", "Layout::Kind::Stage", "Layout::Limits"],
		),

		(
			"Substrate/Eliminate/Source/Stage/Emit/Cache.rs",

			&["Layout::Resolve", "Layout::Kind::Emit", "Layout::Limits"],
		),

		(
			"Element/Rest/Configuration/Build/Cache.rs",

			&["Layout::Resolve", "Layout::Kind::Rest_Build", "Layout::Limits"],
		),

		(
			"Element/Rest/Configuration/Source/Test/Build/Cache.rs",

			&[
				"Layout::Directory",

				"Layout::Kind::Rest_Test_Compile",

				"Layout::Limits",
			],
		),

		(
			"Element/Rest/Configuration/Source/Bundler/Cache.rs",

			&["Layout::Limits", "Layout::Kind::Rest_Build"],
		),

		(
			"Element/Maintain/Configuration/Source/Build/Transaction/Frontend/Run.rs",

			&["Layout::Resolve", "Layout::Kind::Frontend", "Layout::Knob"],
		),

		(
			"Element/Maintain/Configuration/Source/Build/Transaction/Bundle/Cache/Run.rs",

			&["Layout::Resolve", "Layout::Kind::Bundle", "Layout::Knob"],
		),

		(
			"Element/Mountain/Composition/Configuration/Source/Registry/SettleRegistries/Reactor.rs",

			&["Layout::Resolve", "Layout::Kind::Registry", "Limits_From_Env"],
		),

		(
			"Element/Rest/Configuration/Source/Fact/Scan/Cache/Config/From_Env.rs",

			&["Layout::Directory", "Layout::Kind::Fact"],
		),

		(
			"Substrate/Hosted/Source/Scan/Cache.rs",

			&["Layout::Resolve", "Layout::Kind::Scan", "Layout::Limits"],
		),

		(
			"Element/Mountain/Configuration/Build/Reactor/Manifest.rs",

			&[
				"Layout::Directory",

				"Layout::Kind::Mountain_Script",

				"Layout::Limits",
			],
		),

		(
			"Element/Maintain/Configuration/Source/Documentation/Render/Crate.rs",

			&["Layout::Limits", "Layout::Kind::Stage"],
		),
	];

	let mut Out: Vec<String> = Vec::new();

	let Layout_Text = Hosted::Scan::File::Text(&Root.join(LAYOUT))
		.ok()
		.map(|Text| Text.to_string())
		.unwrap_or_default();

	for &Marker in LAYOUT_MARKERS {
		if !Layout_Text.contains(Marker) {
			Out.push(format!(
				"{LAYOUT}: missing cache layout marker `{Marker}`"
			));
		}
	}

	for &(Relative, Markers) in OWNERS {
		let Ok(Text) = Hosted::Scan::File::Text(&Root.join(Relative)) else {
			Out.push(format!("{Relative}: missing cache owner source"));

			continue;
		};

		let Code = Code_Text(&Text);

		for &Marker in Markers {
			if !Code.contains(Marker) {
				Out.push(format!(
					"{Relative}: cache owner does not resolve through Layout (`{Marker}` missing)"
				));
			}
		}

		Out.extend(Cache_Layout_Source_Violations(Relative, &Text));
	}

	let Derivation = Hosted::Scan::File::Text(
		&Root.join("Substrate/Hosted/Source/Derivation/Incremental.rs"),
	)
	.ok()
	.map(|Text| Text.to_string())
	.unwrap_or_default();

	if !Derivation.contains("land-deriver-cache-v1")

		|| !Derivation.contains("LAND_DERIVER_CACHE_DIR")

	{
		Out.push(String::from(
			"Substrate/Hosted/Source/Derivation/Incremental.rs: documented OS-temp cache-root exception drifted"
		));
	}

	Out
}

/// Static guard for package-scoped Identity revision and dependency identity.
fn Identity_Scoped_Guard(Root: &Path) -> (bool, String) {

	let Digest = Hosted::Scan::File::Text(
		&Root.join("Substrate/Identity/Source/Snapshot/Digest.rs"),
	)
	.ok()
	.map(|Text| Text.to_string())
	.unwrap_or_default();

	let Snapshot = Hosted::Scan::File::Text(
		&Root.join("Substrate/Identity/Source/Snapshot.rs"),
	)
	.ok()
	.map(|Text| Text.to_string())
	.unwrap_or_default();

	let Read = Hosted::Scan::File::Text(
		&Root.join("Substrate/Identity/Source/Snapshot/Read.rs"),
	)
	.ok()
	.map(|Text| Text.to_string())
	.unwrap_or_default();

	let Dependency = Hosted::Scan::File::Text(
		&Root.join("Substrate/Identity/Source/Dependency.rs"),
	)
	.ok()
	.map(|Text| Text.to_string())
	.unwrap_or_default();

	let mut Missing: Vec<&str> = Vec::new();

	if !Digest.contains("&Snapshot.Tree") {
		Missing.push("Snapshot::Digest seals Snapshot.Tree only");
	}

	if !Snapshot.contains("pub Tree:Tree::SnapshotTree") {
		Missing.push("Snapshot::Struct Tree field");
	}

	if !Read.contains("Tree:super::Tree::SnapshotTree") {
		Missing.push("Snapshot::Read semantic package tree");
	}

	if !Dependency.contains("land.identity.dependency-closure/1") {
		Missing.push("Dependency package closure schema");
	}

	if !Dependency.contains("Closure_Rows") {
		Missing.push("Dependency closure rows");
	}

	(
		Missing.is_empty(),

		match Missing.is_empty() {
			true => String::new(),

			false => format!("missing: {}", Missing.join(", ")),
		},
	)
}

/// Dependency keys a manifest references through `workspace = true`.
fn Workspace_References(Manifest: &toml::Value) -> Vec<String> {

	let mut Out: Vec<String> = Vec::new();

	let mut Collect = |Container: &toml::Value| {
		for Table in ["dependencies", "build-dependencies", "dev-dependencies"]
		{
			if let Some(Entries) =
				Container.get(Table).and_then(|Each| Each.as_table())

			{
				for (Key, Value) in Entries {
					if Value.get("workspace").and_then(|Each| Each.as_bool())

						== Some(true)

					{
						Out.push(Key.clone());
					}
				}
			}
		}
	};

	Collect(Manifest);

	if let Some(Targets) =
		Manifest.get("target").and_then(|Each| Each.as_table())

	{
		for Target in Targets.values() {
			Collect(Target);
		}
	}

	Out.sort();

	Out.dedup();

	Out
}

/// Walk crate directories: a child counts as a crate when it carries a
/// `Cargo.toml` (and is not a nested workspace); excluded prefixes prune the
/// subtree, so documentation and node_modules trees are never walked.
fn Walk_Crate_Directories(
	Root: &Path,

	Directory: &Path,

	Excluded: &[String],

	Out: &mut Vec<String>,

	Is_Root: bool,
) {

	if !Is_Root && !Directory.join("Cargo.toml").is_file() {
		return;
	}

	if !Directory.starts_with(Root) {
		return;
	}

	let Relative_Text = Hosted::Path::Relative_Or::Fn(Root, Directory);

	if Hosted::Workspace::Excludes(Excluded, &Relative_Text) {
		return;
	}

	if !Is_Root {
		if let Ok(Text) =
			Hosted::Scan::File::Text(&Directory.join("Cargo.toml"))

		{
			if toml::from_str::<toml::Value>(&Text)
				.ok()
				.and_then(|Each| Each.get("workspace").cloned())
				.is_some()

			{
				return;
			}
		}

		Out.push(Relative_Text);
	}

	let mut Paths: Vec<PathBuf> = Hosted::Walk::Entries::Fn(Directory);

	Paths.sort();

	for Path in Paths {
		if Path.is_dir() {
			Walk_Crate_Directories(Root, &Path, Excluded, Out, false);
		}
	}
}

/// Discover every crate manifest directory under `Element/` and `Substrate/`,
/// honouring `[workspace] exclude` and nested workspaces.
fn Discovered_Crate_Directories(
	Root: &Path,

	Manifest: &toml::Value,
) -> Vec<String> {

	let Excluded: Vec<String> = Hosted::Workspace::Parse(Manifest)
		.map(|Each| Each.Excluded)
		.unwrap_or_default();

	let mut Out: Vec<String> = Vec::new();

	for Group in ["Substrate", "Element"] {
		Walk_Crate_Directories(
			Root,

			&Root.join(Group),

			&Excluded,

			&mut Out,

			true,
		);
	}

	Out.sort();

	Out.dedup();

	Out
}

/// Workspace graph completeness: discovered crate manifests match
/// `[workspace] members`, member `workspace = true` keys resolve in
/// `[workspace.dependencies]`, and internal workspace dependency entries point
/// at current members and are referenced by at least one member.
fn Workspace_Graph_Violations(Root: &Path, Members: &[String]) -> Vec<String> {

	let Root_Text = Hosted::Scan::File::Text(&Root.join("Cargo.toml"))
		.ok()
		.map(|Text| Text.to_string())
		.unwrap_or_default();

	let Root_Manifest: Option<toml::Value> = toml::from_str(&Root_Text).ok();

	let mut Out: Vec<String> = Vec::new();

	if let Some(Manifest) = &Root_Manifest {
		for Each in Discovered_Crate_Directories(Root, Manifest) {
			if !Members.iter().any(|Member| *Member == Each) {
				Out.push(format!(
					"orphan crate manifest `{Each}/Cargo.toml` is not listed in [workspace] members"
				));
			}
		}
	}

	for Member in Members {
		if !Root.join(Member).join("Cargo.toml").is_file() {
			Out.push(format!("workspace member `{Member}` has no Cargo.toml"));
		}
	}

	let Dependencies = Root_Manifest
		.as_ref()
		.and_then(|Each| Each.get("workspace"))
		.and_then(|Each| Each.get("dependencies"))
		.and_then(|Each| Each.as_table());

	let mut Keys: Vec<String> = Root_Manifest
		.as_ref()
		.and_then(|Each| Hosted::Workspace::Parse(Each).ok())
		.map(|Each| Each.Dependencies)
		.unwrap_or_default();

	Keys.sort();

	let mut Referenced: Vec<String> = Vec::new();

	for Member in Members {
		let Some(Manifest) = Member_Manifest(Root, Member) else {
			continue;
		};

		for Key in Workspace_References(&Manifest) {
			if !Keys.contains(&Key) {
				Out.push(format!(
					"{Member}: dependency `{Key}` uses workspace = true but [workspace.dependencies] has no `{Key}`"
				));
			}

			Referenced.push(Key);
		}
	}

	Referenced.sort();

	Referenced.dedup();

	if let Some(Table) = Dependencies {
		let mut Internal: Vec<String> = Vec::new();

		for (Key, Value) in Table {
			let Some(Path) = Value.get("path").and_then(|Each| Each.as_str())

			else {
				continue;
			};

			let Path_Text = Hosted::Path::Slash::Fn(Path);

			if !(Path_Text.starts_with("Element/")
				|| Path_Text.starts_with("Substrate/"))

			{
				continue;
			}

			Internal.push(Key.clone());

			if !Members.iter().any(|Member| *Member == Path_Text) {
				Out.push(format!(
					"[workspace.dependencies] `{Key}` points at `{Path_Text}`, which is not a workspace member"
				));
			}
		}

		for Key in Internal {
			if !Referenced.contains(&Key) {
				Out.push(format!(
					"internal [workspace.dependencies] `{Key}` is not referenced by any member"
				));
			}
		}
	}

	Out.sort();

	Out.dedup();

	Out
}

/// Drift between root `.cargo/config.toml` and the TemplateCore CargoConfig
/// Head/Tail owner. The projection is the exact concatenation of the two
/// authored TOML sources; any other content is stale or hand-edited.
fn Cargo_Config_Projection_Violations(Root: &Path) -> Vec<String> {

	let Head = std::fs::read_to_string(Root.join(CARGO_CONFIG_HEAD));

	let Tail = std::fs::read_to_string(Root.join(CARGO_CONFIG_TAIL));

	let Actual = std::fs::read_to_string(Root.join(CARGO_CONFIG));

	match (Head, Tail, Actual) {
		(Ok(Head), Ok(Tail), Ok(Actual)) => {
			let Expected = format!("{Head}{Tail}");

			if Actual == Expected {
				return Vec::new();
			}

			let mut Line = 0usize;

			for (Index, (Left, Right)) in
				Actual.lines().zip(Expected.lines()).enumerate()

			{
				if Left != Right {
					Line = Index + 1;

					break;
				}
			}

			if Line == 0 {
				Line = Actual.lines().count().min(Expected.lines().count()) + 1;
			}

			vec![format!(
				"{CARGO_CONFIG}: differs from the TemplateCore CargoConfig Head/Tail projection (first differing line {Line}); regenerate with `cargo run -q -p Maintain -- Template`"
			)]
		},

		(Err(Why), ..) => {
			vec![format!("{CARGO_CONFIG_HEAD}: {Why}")]
		},

		(_, Err(Why), _) => {
			vec![format!("{CARGO_CONFIG_TAIL}: {Why}")]
		},

		(_, _, Err(Why)) => {
			vec![format!("{CARGO_CONFIG}: {Why}")]
		},
	}
}

/// Whether `Value` has a table key `Key` anywhere below it.
fn ContainsKey(Value: &toml::Value, Key: &str) -> bool {

	match Value {
		toml::Value::Table(Table) => {
			Table.iter().any(|(Name, Child)| {
				Name.as_str() == Key || ContainsKey(Child, Key)
			})
		},

		toml::Value::Array(Items) => {
			Items.iter().any(|Child| ContainsKey(Child, Key))
		},

		_ => false,
	}
}

/// Print the standalone `Tools BuildConfig` report and return its exit code.
pub fn Run(Root: &Path) -> i32 {

	let Report = Check(Root);

	let mut Passed = 0usize;

	let mut Failed = 0usize;

	for Result in &Report.Results {
		if Result.Level == ::ValidateModel::Report::Level::Pass {
			Passed += 1;

			println!("PASS {}", Result.Check);
		}
	}

	for Result in &Report.Results {
		if Result.Level == ::ValidateModel::Report::Level::Error {
			Failed += 1;

			if Result.Detail.is_empty() {
				eprintln!("FAIL {}", Result.Check);
			} else {
				eprintln!("FAIL {} :: {}", Result.Check, Result.Detail);
			}
		}
	}

	println!("\n{Passed} passed, {Failed} failed");

	match Failed {
		0 => 0,

		_ => 1,
	}
}

#[cfg(test)]
#[path = "BuildConfig/Tests.rs"]
mod Tests;
