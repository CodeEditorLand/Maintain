//! Unit tests for `Tools::BuildConfig`.

use std::path::{Path, PathBuf};

use super::{
	Boundary_Violations,
	Build_Script_Watch_Violations,
	Cache_Layout_Source_Violations,
	Cache_Layout_Violations,
	Cache_Source_Violations,
	Check,
	ContainsKey,
	Feature_Split,
	Hot_Packages,
	Identity_Inventory_Guard,
	Identity_Scoped_Guard,
	Mountain_Build_Dependencies,
	Workspace_Boundary_Violations,
	Workspace_Graph_Violations,
};

fn RepoRoot() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.ancestors()
		.find(|Each| Each.join("pnpm-workspace.yaml").is_file())
		.expect("workspace root above the Maintain manifest")
		.to_path_buf()
}

#[test]
fn ContainsKeyFindsNestedLtoSettings() {
	let Value:toml::Value = toml::from_str("[profile.release]\nlto = true\n")
		.expect("parse fixture");

	assert!(ContainsKey(&Value, "lto"));

	let Value:toml::Value =
		toml::from_str("[build]\njobs = 4\n").expect("parse fixture");

	assert!(!ContainsKey(&Value, "lto"));
}

#[test]
fn RepositoryBuildConfigPasses() {
	let Report = Check(&RepoRoot());

	let Failures = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == ::ValidateModel::Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect::<Vec<_>>();

	assert!(Failures.is_empty(), "build config checks failed: {Failures:?}");

	let Passed = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == ::ValidateModel::Report::Level::Pass)
		.count();

	assert!(Passed >= 15, "expected the ported checks, got {Passed}");
}

#[test]
fn ConfigProfileJobsAndLtoAreReported() {
	let Root = std::env::temp_dir()
		.join(format!("land-build-config-test-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join(".cargo"))
		.expect("cargo config directory");

	std::fs::write(
		Root.join(".cargo/config.toml"),
		"[build]\ntarget-dir = \"Target\"\njobs = 8\n\n\
		 [profile.dev.package.\"*\"]\nincremental = false\n\n\
		 [profile.release]\nlto = true\n",
	)
	.expect("write config fixture");

	std::fs::write(
		Root.join("Cargo.toml"),
		"[profile.release]\nlto = false\ncodegen-units = 1\npanic = \
		 \"abort\"\nstrip = true\n",
	)
	.expect("write manifest fixture");

	let Report = Check(&Root);

	let Failed:Vec<&str> = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == ::ValidateModel::Report::Level::Error)
		.map(|Each| Each.Check.as_str())
		.collect();

	for Expected in [
		".cargo/config.toml defines no [profile.release] table",
		".cargo/config.toml defines no lto setting",
	] {
		assert!(
			Failed.contains(&Expected),
			"missing `{Expected}` in {Failed:?}"
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn HotPackagesListsRootDevTablesWithoutWildcard() {
	let Config:toml::Value = toml::from_str(
		"[profile.dev.package.\"*\"]\nopt-level = 0\n\n\
		 [profile.dev.package.serde]\nopt-level = 3\n",
	)
	.expect("parse fixture");

	assert_eq!(Hot_Packages(&Config), vec![String::from("serde")]);
}

#[test]
fn FeatureSplitDetectsStoreFeatureEnablersAndOptionalFeatures() {
	let Root = std::env::temp_dir().join(format!(
		"land-build-config-feature-split-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	for (Member, Text) in [
		(
			"Substrate/Store",
			"[package]\nname = \"Store\"\nversion = \"0.0.1\"\n\n\
			 [features]\ndefault = []\nConsole = []\n",
		),
		(
			"Element/Rest",
			"[package]\nname = \"Rest\"\nversion = \"0.0.1\"\n\n\
			 [dependencies]\nStore = { workspace = true, features = [\"Console\"] }\n",
		),
	] {
		std::fs::create_dir_all(Root.join(Member)).expect("fixture directory");

		std::fs::write(Root.join(Member).join("Cargo.toml"), Text)
			.expect("write fixture manifest");
	}

	let Members =
		vec![String::from("Substrate/Store"), String::from("Element/Rest")];

	let Split = Feature_Split(&Root, &Members);

	assert!(
		Split
			.iter()
			.any(|Each| Each.contains("declares optional feature `Console`")),
		"missing Store feature finding: {Split:?}"
	);

	assert!(
		Split.iter().any(|Each| Each.contains("enables Store features")),
		"missing Rest enabler finding: {Split:?}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn BoundaryViolationsRefuseRestOnMaintainAndKeepMaintainRestEdge() {
	let Root = std::env::temp_dir()
		.join(format!("land-build-config-boundary-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	for (Member, Text) in [
		(
			"Element/Rest",
			"[package]\nname = \"Rest\"\nversion = \"0.0.1\"\n\n\
			 [dependencies]\nMaintain = { workspace = true }\n",
		),
		(
			"Element/Maintain",
			"[package]\nname = \"Maintain\"\nversion = \"0.0.1\"\n\n\
			 [dependencies]\nRest = { workspace = true }\n",
		),
	] {
		std::fs::create_dir_all(Root.join(Member)).expect("fixture directory");

		std::fs::write(Root.join(Member).join("Cargo.toml"), Text)
			.expect("write fixture manifest");
	}

	let Members =
		vec![String::from("Element/Rest"), String::from("Element/Maintain")];

	let Violations = Boundary_Violations(&Root, &Members);

	assert!(
		Violations
			.iter()
			.any(|Each| Each == "Rest must not depend on Maintain"),
		"missing Rest boundary finding: {Violations:?}"
	);

	assert!(
		!Violations.iter().any(|Each| Each.starts_with("Maintain must keep")),
		"Maintain's documented Rest edge was rejected: {Violations:?}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn MountainBuildDependenciesExcludeMaintainAndRest() {
	let Root = std::env::temp_dir().join(format!(
		"land-build-config-mountain-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Element/Mountain")).expect("mountain dir");

	std::fs::write(
		Root.join("Element/Mountain/Cargo.toml"),
		"[package]\nname = \"Mountain\"\nversion = \"0.0.0\"\n\n[build-dependencies]\nHosted = { workspace = true }\nMaintain = { workspace = true }\nRest = { workspace = true }\n",
	)
	.expect("write manifest");

	let Bad = Mountain_Build_Dependencies(&Root);

	assert!(Bad.iter().any(|Each| Each == "Maintain"));

	assert!(Bad.iter().any(|Each| Each == "Rest"));

	std::fs::write(
		Root.join("Element/Mountain/Cargo.toml"),
		"[package]\nname = \"Mountain\"\nversion = \"0.0.0\"\n\n[build-dependencies]\nHosted = { workspace = true }\nMountainComposition = { workspace = true }\n",
	)
	.expect("write manifest");

	let Good = Mountain_Build_Dependencies(&Root);

	assert!(Good.iter().any(|Each| Each == "MountainComposition"));

	assert!(!Good.iter().any(|Each| Each == "Maintain" || Each == "Rest"));

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn BuildScriptWatchViolationsRefusePlainMissingAndOverBroadWatches() {
	let Root = std::env::temp_dir().join(format!(
		"land-build-config-watch-bad-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Element/Demo/Configuration"))
		.expect("fixture directory");

	std::fs::write(
		Root.join("Element/Demo/Cargo.toml"),
		"[package]\nname = \"Demo\"\nversion = \"0.0.0\"\nbuild = \"Configuration/Build.rs\"\n",
	)
	.expect("write manifest");

	std::fs::write(
		Root.join("Element/Demo/Configuration/Build.rs"),
		"fn main() {\n\tlet mut Directives = Build::New();\n\tDirectives.Watch(\"Missing.rs\");\n\tDirectives.Watch_Existing(\"Documentation/Doc.md\");\n\tprintln!(\"cargo:rerun-if-changed=Missing.rs\");\n}\n",
	)
	.expect("write build script");

	let Members = vec![String::from("Element/Demo")];

	let Violations = Build_Script_Watch_Violations(&Root, &Members);

	assert!(
		Violations.iter().any(|Each| Each.contains("plain Watch/Watch_Exact")),
		"plain Watch was accepted: {Violations:?}"
	);

	assert!(
		Violations
			.iter()
			.any(|Each| Each.contains("over-broad `Documentation`")),
		"over-broad Documentation watch was accepted: {Violations:?}"
	);

	assert!(
		Violations.iter().any(|Each| Each.contains("unguarded rerun-if-changed")),
		"unguarded raw println was accepted: {Violations:?}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn BuildScriptWatchViolationsAcceptGuardedExistingWatches() {
	let Root = std::env::temp_dir().join(format!(
		"land-build-config-watch-good-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Element/Demo/Configuration"))
		.expect("fixture directory");

	std::fs::write(
		Root.join("Element/Demo/Cargo.toml"),
		"[package]\nname = \"Demo\"\nversion = \"0.0.0\"\nbuild = \"Configuration/Build.rs\"\n",
	)
	.expect("write manifest");

	std::fs::write(
		Root.join("Element/Demo/Configuration/Build.rs"),
		"fn main() {\n\tlet mut Directives = Build::New();\n\tDirectives.Watch_Existing(\"Configuration/Source/Thing.rs\");\n\tif std::path::Path::new(\"Proto/Thing.proto\").exists() {\n\t\tprintln!(\"cargo:rerun-if-changed=Proto/Thing.proto\");\n\t}\n}\n",
	)
	.expect("write build script");

	let Members = vec![String::from("Element/Demo")];

	let Violations = Build_Script_Watch_Violations(&Root, &Members);

	assert!(Violations.is_empty(), "guarded watches were rejected: {Violations:?}");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn IdentityInventoryGuardRequiresSemanticFilterAndIndexExclusion() {
	let Root = std::env::temp_dir().join(format!(
		"land-build-config-identity-guard-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Substrate/Identity/Source/Inventory"))
		.expect("inventory directory");

	std::fs::create_dir_all(Root.join("Substrate/Identity/Source/Snapshot"))
		.expect("snapshot directory");

	std::fs::write(
		Root.join("Substrate/Identity/Source/Inventory/Read.rs"),
		"for Each in [\"HEAD\", \"refs\", \"packed-refs\", \"index\"] {}\n",
	)
	.expect("write inventory fixture");

	std::fs::write(
		Root.join("Substrate/Identity/Source/Snapshot/Read.rs"),
		"fn Fn() {}\n",
	)
	.expect("write snapshot fixture");

	let (Filtered, _) = Identity_Inventory_Guard(&Root);

	assert!(!Filtered, "unfiltered inventory was accepted");

	std::fs::write(
		Root.join("Substrate/Identity/Source/Inventory/Read.rs"),
		"fn Semantic_Entry() { let _ = \".git\"; }\nconst EXCLUDED_DIRECTORIES:&[&str] = &[\".git\"];\nfor Each in [\"HEAD\", \"refs\", \"packed-refs\"] {}\n",
	)
	.expect("write filtered inventory fixture");

	std::fs::write(
		Root.join("Substrate/Identity/Source/Snapshot/Read.rs"),
		"fn In_Inventory() {}\n",
	)
	.expect("write filtered snapshot fixture");

	let (Filtered, Detail) = Identity_Inventory_Guard(&Root);

	assert!(Filtered, "filtered inventory was rejected: {Detail}");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn MountainManifestsExcludeMaintainAndRest() {
	let Root = std::env::temp_dir().join(format!(
		"land-build-config-mountain-deps-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Element/Mountain/Composition")).expect("composition dir");

	std::fs::write(
		Root.join("Element/Mountain/Cargo.toml"),
		"[package]\nname = \"Mountain\"\nversion = \"0.0.0\"\n\n[dependencies]\nMaintain = { workspace = true }\n\n[build-dependencies]\nMountainComposition = { workspace = true }\n",
	)
	.expect("write mountain manifest");

	std::fs::write(
		Root.join("Element/Mountain/Composition/Cargo.toml"),
		"[package]\nname = \"MountainComposition\"\nversion = \"0.0.0\"\n\n[dependencies]\nStore = { workspace = true }\nRest = { workspace = true }\n",
	)
	.expect("write composition manifest");

	assert!(Manifest_Dependency_Packages(&Root, "Element/Mountain")
		.iter()
		.any(|Each| Each == "Maintain"));

	assert!(Manifest_Dependency_Packages(&Root, "Element/Mountain/Composition")
		.iter()
		.any(|Each| Each == "Rest"));

	std::fs::write(
		Root.join("Element/Mountain/Cargo.toml"),
		"[package]\nname = \"Mountain\"\nversion = \"0.0.0\"\n\n[dependencies]\nHosted = { workspace = true }\n\n[build-dependencies]\nHosted = { workspace = true }\nMountainComposition = { workspace = true }\n",
	)
	.expect("write clean mountain manifest");

	std::fs::write(
		Root.join("Element/Mountain/Composition/Cargo.toml"),
		"[package]\nname = \"MountainComposition\"\nversion = \"0.0.0\"\n\n[dependencies]\nStore = { workspace = true }\nGenerator = { workspace = true }\n",
	)
	.expect("write clean composition manifest");

	assert!(!Manifest_Dependency_Packages(&Root, "Element/Mountain")
		.iter()
		.any(|Each| Each == "Maintain"));

	assert!(!Manifest_Dependency_Packages(&Root, "Element/Mountain/Composition")
		.iter()
		.any(|Each| Each == "Maintain" || Each == "Rest"));

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn WorkspaceBoundaryViolationsRefuseLayerInversionMaintainDependencyProfileAndCycle() {
	let Root = std::env::temp_dir().join(format!(
		"land-build-config-boundary-bad-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	for (Member, Text) in [
		("Substrate/Core", "[package]\nname = \"Core\"\nversion = \"0.0.0\"\n"),
		(
			"Element/App",
			"[package]\nname = \"App\"\nversion = \"0.0.0\"\n\n[dependencies]\nCore = { workspace = true }\nMaintain = { workspace = true }\n",
		),
		(
			"Element/Maintain",
			"[package]\nname = \"Maintain\"\nversion = \"0.0.0\"\n\n[dependencies]\nApp = { workspace = true }\n",
		),
		(
			"Element/Bad",
			"[package]\nname = \"Bad\"\nversion = \"0.0.0\"\n\n[profile.dev]\nopt-level = 0\n",
		),
		(
			"Substrate/Leaky",
			"[package]\nname = \"Leaky\"\nversion = \"0.0.0\"\n\n[dependencies]\nApp = { workspace = true }\n",
		),
	] {
		std::fs::create_dir_all(Root.join(Member)).expect("fixture member");

		std::fs::write(Root.join(Member).join("Cargo.toml"), Text)
			.expect("write fixture manifest");
	}

	let Members = vec![
		String::from("Substrate/Core"),
		String::from("Element/App"),
		String::from("Element/Maintain"),
		String::from("Element/Bad"),
		String::from("Substrate/Leaky"),
	];

	let Violations = Workspace_Boundary_Violations(&Root, &Members);

	for Expected in [
		"Substrate crate must not depend on Element crate App",
		"must not depend on the top-level Maintain consumer",
		"member manifest declares a [profile] table",
		"dependency cycle:",
	] {
		assert!(
			Violations.iter().any(|Each| Each.contains(Expected)),
			"missing `{Expected}` in {Violations:?}"
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn WorkspaceBoundaryViolationsAcceptCleanLayerAndAcyclicGraph() {
	let Root = std::env::temp_dir().join(format!(
		"land-build-config-boundary-good-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	for (Member, Text) in [
		("Substrate/Core", "[package]\nname = \"Core\"\nversion = \"0.0.0\"\n"),
		(
			"Element/App",
			"[package]\nname = \"App\"\nversion = \"0.0.0\"\n\n[dependencies]\nCore = { workspace = true }\n",
		),
		(
			"Element/Maintain",
			"[package]\nname = \"Maintain\"\nversion = \"0.0.0\"\n\n[dependencies]\nApp = { workspace = true }\n",
		),
	] {
		std::fs::create_dir_all(Root.join(Member)).expect("fixture member");

		std::fs::write(Root.join(Member).join("Cargo.toml"), Text)
			.expect("write fixture manifest");
	}

	let Members = vec![
		String::from("Substrate/Core"),
		String::from("Element/App"),
		String::from("Element/Maintain"),
	];

	let Violations = Workspace_Boundary_Violations(&Root, &Members);

	assert!(Violations.is_empty(), "clean graph was rejected: {Violations:?}");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CacheSourceViolationsRefuseVersionMtimeSizeAndWatchTokens() {
	let Bad = "let V = env!(\"CARGO_PKG_VERSION\");\nlet Meta = std::fs::metadata(P)?;\nlet T = Meta.modified();\nlet S = Meta.file_size();\nlet L = Meta.len();\nprintln!(\"cargo:rerun-if-changed=X\");\n";

	let Violations = Cache_Source_Violations("Key.rs", Bad);

	for Expected in [
		"CARGO_PKG_VERSION",
		".modified()",
		"file_size()",
		"Meta.len",
		"rerun-if-changed",
	] {
		assert!(
			Violations.iter().any(|Each| Each.contains(Expected)),
			"missing `{Expected}` in {Violations:?}"
		);
	}

	let Good = "let Key = Hosted::Stage::Digest_Parts(&[\"land.stage-cache-producer/1\"]);\n";

	assert!(Cache_Source_Violations("Key.rs", Good).is_empty());

	let Commented = "// never use .modified(), file_size(), Meta.len or CARGO_PKG_VERSION in a key\nlet Key = 1;\n";

	assert!(
		Cache_Source_Violations("Key.rs", Commented).is_empty(),
		"comment prose must not trip the token scan"
	);
}

#[test]
fn IdentityScopedGuardRequiresTreeSealAndDependencyClosure() {
	let Root = std::env::temp_dir().join(format!(
		"land-build-config-identity-scoped-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Substrate/Identity/Source/Snapshot"))
		.expect("snapshot directory");

	std::fs::write(
		Root.join("Substrate/Identity/Source/Snapshot/Digest.rs"),
		"Seal::Fn(Profile, &Name, Snapshot);\n",
	)
	.expect("write digest fixture");

	std::fs::write(
		Root.join("Substrate/Identity/Source/Snapshot.rs"),
		"pub struct Struct { pub Reference:String }\n",
	)
	.expect("write snapshot fixture");

	std::fs::write(
		Root.join("Substrate/Identity/Source/Snapshot/Read.rs"),
		"fn Fn() {}\n",
	)
	.expect("write read fixture");

	std::fs::write(
		Root.join("Substrate/Identity/Source/Dependency.rs"),
		"Seal::Fn(Profile, &Name, Closure.as_str());\n",
	)
	.expect("write dependency fixture");

	let (Scoped, _) = Identity_Scoped_Guard(&Root);

	assert!(!Scoped, "unscoped Identity was accepted");

	std::fs::write(
		Root.join("Substrate/Identity/Source/Snapshot/Digest.rs"),
		"Seal::Fn(Profile, &Name, &Snapshot.Tree);\n",
	)
	.expect("write scoped digest fixture");

	std::fs::write(
		Root.join("Substrate/Identity/Source/Snapshot.rs"),
		"pub struct Struct { pub Tree:Tree::Struct }\n",
	)
	.expect("write scoped snapshot fixture");

	std::fs::write(
		Root.join("Substrate/Identity/Source/Snapshot/Read.rs"),
		"Tree:super::Tree::Struct { Entries }\n",
	)
	.expect("write scoped read fixture");

	std::fs::write(
		Root.join("Substrate/Identity/Source/Dependency.rs"),
		"const Schema:&str = \"land.identity.dependency-closure/1\";\nfn Closure_Rows() {}\n",
	)
	.expect("write scoped dependency fixture");

	let (Scoped, Detail) = Identity_Scoped_Guard(&Root);

	assert!(Scoped, "scoped Identity was rejected: {Detail}");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn WorkspaceGraphViolationsRefuseOrphanMemberUnresolvedDependencyAndStaleEntries() {
	let Root = std::env::temp_dir().join(format!(
		"land-build-config-graph-bad-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Element/App")).expect("app dir");

	std::fs::create_dir_all(Root.join("Element/Orphan")).expect("orphan dir");

	std::fs::write(
		Root.join("Cargo.toml"),
		"[workspace]\nmembers = [\"Element/App\", \"Element/Missing\"]\n\n[workspace.dependencies]\nStale = { path = \"Element/Gone\" }\nUnused = { path = \"Element/App\" }\n",
	)
	.expect("write root manifest");

	std::fs::write(
		Root.join("Element/App/Cargo.toml"),
		"[package]\nname = \"App\"\nversion = \"0.0.0\"\n\n[dependencies]\nMissingKey = { workspace = true }\n",
	)
	.expect("write app manifest");

	std::fs::write(
		Root.join("Element/Orphan/Cargo.toml"),
		"[package]\nname = \"Orphan\"\nversion = \"0.0.0\"\n",
	)
	.expect("write orphan manifest");

	let Members = vec![String::from("Element/App"), String::from("Element/Missing")];

	let Violations = Workspace_Graph_Violations(&Root, &Members);

	for Expected in [
		"orphan crate manifest `Element/Orphan/Cargo.toml`",
		"workspace member `Element/Missing` has no Cargo.toml",
		"dependency `MissingKey` uses workspace = true",
		"`Stale` points at `Element/Gone`, which is not a workspace member",
		"internal [workspace.dependencies] `Unused` is not referenced by any member",
	] {
		assert!(
			Violations.iter().any(|Each| Each.contains(Expected)),
			"missing `{Expected}` in {Violations:?}"
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn WorkspaceGraphViolationsAcceptCompleteMemberAndDependencyGraph() {
	let Root = std::env::temp_dir().join(format!(
		"land-build-config-graph-good-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Element/Core")).expect("core dir");

	std::fs::create_dir_all(Root.join("Element/App")).expect("app dir");

	std::fs::write(
		Root.join("Cargo.toml"),
		"[workspace]\nmembers = [\"Element/Core\", \"Element/App\"]\n\n[workspace.dependencies]\nCore = { path = \"Element/Core\" }\n",
	)
	.expect("write root manifest");

	std::fs::write(
		Root.join("Element/Core/Cargo.toml"),
		"[package]\nname = \"Core\"\nversion = \"0.0.0\"\n",
	)
	.expect("write core manifest");

	std::fs::write(
		Root.join("Element/App/Cargo.toml"),
		"[package]\nname = \"App\"\nversion = \"0.0.0\"\n\n[dependencies]\nCore = { workspace = true }\n",
	)
	.expect("write app manifest");

	let Members = vec![String::from("Element/Core"), String::from("Element/App")];

	let Violations = Workspace_Graph_Violations(&Root, &Members);

	assert!(Violations.is_empty(), "complete graph was rejected: {Violations:?}");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CacheLayoutGuardAcceptsRepositoryAndRefusesDuplicatedRootOrPolicy() {
	let Root = RepoRoot();

	let Violations = Cache_Layout_Violations(&Root);

	assert!(
		Violations.is_empty(),
		"cache layout guard failed: {Violations:?}"
	);

	let Bad = "fn Collect() {\n let Dir = Root.join(\"stage-cache\");\n let Limits = Hosted::Cache::Limits::From_Env(\"LAND_STAGE_CACHE\");\n let Shared = Hosted::Cache::Shared::Root(Root);\n}\n";

	let Found = Cache_Layout_Source_Violations(
		"Substrate/Hosted/Source/Stage/Cache.rs",
		Bad,
	);

	for Expected in [
		"stage-cache",
		"LAND_STAGE_CACHE",
		"Limits::From_Env",
		"Shared::Root",
	] {
		assert!(
			Found.iter().any(|Each| Each.contains(Expected)),
			"missing `{Expected}` in {Found:?}"
		);
	}

	let Commented = "// \"stage-cache\" LAND_STAGE_CACHE Limits::From_Env( Shared::Root(\nfn Fn() { let _ = Hosted::Cache::Layout::Resolve(Root, Hosted::Cache::Layout::Kind::Stage); }\n";

	assert!(
		Cache_Layout_Source_Violations(
			"Substrate/Hosted/Source/Stage/Cache.rs",
			Commented,
		)
		.is_empty(),
		"comment prose must not trip the cache layout scan"
	);

	let Good = "fn Fn() { let _ = Hosted::Cache::Layout::Limits(Hosted::Cache::Layout::Kind::Stage); }\n";

	assert!(
		Cache_Layout_Source_Violations(
			"Substrate/Hosted/Source/Stage/Cache.rs",
			Good,
		)
		.is_empty()
	);
}

#[test]
fn CacheLayoutGuardKeepsDocumentedExceptionsAndReportsMissingLayout() {
	let Registry_Legacy = "fn Limits_From_Env() { let _ = Env_U64(\"LAND_REACTOR_REGISTRY_CACHE_MAX_RECORDS\"); }\n";

	assert!(
		Cache_Layout_Source_Violations(
			"Element/Mountain/Composition/Configuration/Source/Registry/SettleRegistries/Reactor.rs",
			Registry_Legacy,
		)
		.is_empty(),
		"the documented Registry legacy env adapter must stay allowed"
	);

	let Empty = std::env::temp_dir().join(format!(
		"land-build-config-cache-layout-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Empty);

	std::fs::create_dir_all(&Empty).expect("empty fixture root");

	let Violations = Cache_Layout_Violations(&Empty);

	assert!(
		Violations
			.iter()
			.any(|Each| Each.contains("missing cache layout marker")),
		"missing Layout markers must be reported: {Violations:?}"
	);

	assert!(
		Violations.iter().any(|Each| {
			Each.contains("documented OS-temp cache-root exception drifted")
		}),
		"missing Derivation temp-root exception markers must be reported: {Violations:?}"
	);

	let _ = std::fs::remove_dir_all(&Empty);
}

#[test]
fn CacheLayoutGuardReportsEveryForbiddenFamilyLiteral() {
	const SOURCE:&str = "Cache.rs";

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
		let Source = format!(
			"fn Cache() {{ let _ = Root.join(\"{Directory}\"); }}\n"
		);

		let Found = Cache_Layout_Source_Violations(SOURCE, &Source);

		assert!(
			Found.iter().any(|Each| {
				Each.contains(Directory)
					&& Each.contains("duplicated cache directory literal")
			}),
			"missing `{Directory}` in {Found:?}"
		);
	}

	for Prefix in [
		"LAND_STAGE_CACHE",
		"LAND_REACTOR_EMIT_CACHE",
		"LAND_REACTOR_REST_CACHE",
		"LAND_REACTOR_FRONTEND_CACHE",
		"LAND_REACTOR_BUNDLE_CACHE",
		"LAND_SCAN_CACHE",
		"LAND_MOUNTAIN_SCRIPT_CACHE",
	] {
		let Source = format!(
			"fn Limits() {{ let _ = Environment::Var(\"{Prefix}\"); }}\n"
		);

		let Found = Cache_Layout_Source_Violations(SOURCE, &Source);

		assert!(
			Found.iter().any(|Each| {
				Each.contains(Prefix)
					&& Each.contains("duplicated cache family prefix")
			}),
			"missing `{Prefix}` in {Found:?}"
		);
	}
}
