//! # Build::Transaction::Frontend::Fingerprint: content digest over the frontend stage inputs

/// Format/key version tag; bump when the fingerprint material changes.
const TAG: &str = "maintain-frontend/4";

/// Semantic identity of the Maintain pages generator folded into the key.
/// Bump when pages generation semantics change (never on a rebuild).
pub(crate) const GENERATOR: &str = "Maintain.Frontend.Pages@1";

/// Environment variables that shape the Sky pages build: the frontend-specific
/// route selection and Rest-bundle handoff keys, followed by every define key
/// `Common::Build::Define::Environment::Keys` derives from the shared define
/// table and its `Dev` / `Increment` resolvers. Absolute bundle paths are
/// excluded: the manifest digest and request key already identify their
/// content.
fn Env_Names() -> Vec<&'static str> {
	let mut Names: Vec<&'static str> = vec![
		"Variant",
		Common::Domain::Route::Environment::Route,
		"Pack",
		"ProductFlavor",
		"__LAND_DEFINES__",
		"LAND_REST_BUNDLE_VARIANT",
		"LAND_REST_BUNDLE_BASE",
		"LAND_REST_BUNDLE_MODE",
		"LandBundleCacheKey",
		"LandBundleManifestDigest",
	];

	for Key in Common::Build::Define::Environment::Keys() {
		if !Names.contains(&Key) {
			Names.push(Key);
		}
	}

	Names
}

/// Content digest of the frontend stage inputs, or `None` when the stage
/// cannot be fingerprinted safely (time-based development `Increment`, or a
/// missing compiled Rest tree). The optional generator path is accepted for
/// caller compatibility and is never part of the key: the generator identity
/// is the semantic `GENERATOR` version, not executable size or modification
/// time.
pub(crate) fn Fn(
	Root: &std::path::Path,

	Env: &BBTreeMap<String, String>,

	_Generator: Option<&std::path::Path>,
) -> Option<String> {
	let Effective = Effective_Env(Env);

	if Volatile(&Effective) {
		return None;
	}

	// The explicit test-build identity is part of the frontend key: a test
	// build must not reuse a product frontend (or the embedded/Minimal
	// materialization from a product Rest tree) and vice versa.
	let Test = match crate::Build::Driver::CLI::Environment::Test_Build::Read(
		&Effective,
	) {
		Ok(Axis) => Axis.Identity(),

		Err(_) => return None,
	};

	let mut Material: Vec<u8> = Vec::new();

	Material.extend_from_slice(b"land-frontend-cache-key/1\0");

	Material.extend_from_slice(TAG.as_bytes());

	Material.push(0);

	Material.extend_from_slice(b"test\0");

	Material.extend_from_slice(Test.as_bytes());

	Material.push(0);

	for (Name, Value) in Env_Factors(&Effective) {
		Material.extend_from_slice(b"env\0");

		Material.extend_from_slice(Name.as_bytes());

		Material.push(0);

		Material.extend_from_slice(Value.as_bytes());

		Material.push(0);
	}

	// Sky's own source and configuration, Public assets and Model templates.
	Hash_Tree(&mut Material, "sky", &Root.join("Element/Sky"), &Sky_Excluded)?;

	// Wind's configuration module is imported by Sky's astro.config.ts.
	Hash_Tree(
		&mut Material,
		"wind",
		&Root.join("Element/Wind/Source"),
		&Test_Excluded,
	)?;

	// Worker's built runtime is copied into the frontend root by the
	// materialization step.
	Hash_Tree(
		&mut Material,
		"worker",
		&Root.join("Element/Worker/Target"),
		&Never_Excluded,
	)?;

	// Rest's compiled tree supplies `Static/Application/vs`, extensions,
	// product.json, the manifest and the node_modules links.
	let Rest = Root.join("Element/Rest/Target/Microsoft/VSCode");

	match crate::Build::Transaction::Bundle::Handoff::Source_Digest::Fn(Root) {
		Ok(Digest) => {
			Material.extend_from_slice(b"rest\0");

			Material.extend_from_slice(Digest.as_bytes());

			Material.push(0);
		},

		Err(_) => return None,
	}

	let NodeModules = Rest.join("node_modules");

	if NodeModules.is_dir() {
		match Store::Runtime::Publish::Digest::Fn(&NodeModules) {
			Ok(Digest) => {
				Material.extend_from_slice(b"rest-node-modules\0");

				Material.extend_from_slice(Digest.as_bytes());

				Material.push(0);
			},

			Err(_) => return None,
		}
	}

	// The Maintain pages generator semantics are part of the identity: bump
	// `GENERATOR` when pages generation can change without any Sky source
	// changing. The executable's size and modification time are never part of
	// the key, so rebuilding an unchanged generator keeps the cache warm.
	Material.extend_from_slice(b"generator\0");

	Material.extend_from_slice(GENERATOR.as_bytes());

	Material.push(0);

	Some(Hosted::Digest::Bytes::Fn(&Material))
}

/// The effective child environment: the driver's process environment with the
/// resolved `Env` pairs overriding it, matching `Command::envs` inheritance.
fn Effective_Env(Env: &BBTreeMap<String, String>) -> BBTreeMap<String, String> {
	let mut Out: BBTreeMap<String, String> =
		Hosted::Environment::Read::Vars().into_iter().collect();

	for (Key, Value) in Env {
		Out.insert(Key.clone(), Value.clone());
	}

	Out
}

/// Whether the pages embed a value that changes on every run: the time-based
/// development `Increment` (`Common::Build::Increment::Resolve`).
fn Volatile(Env: &BBTreeMap<String, String>) -> bool {
	let Set = |Name: &str| {
		Env.get(Name).map(|Value| !Value.trim().is_empty()).unwrap_or(false)
	};

	if Set("__INCREMENT__") || Set("Increment") {
		return false;
	}

	Env.get(Hosted::Environment::Typed::NODE_ENV).map(String::as_str)
		!= Some(crate::Configuration::Profile::CLI::Merge::Flags::Node_Environment_Production)
}

/// The environment factors of the key in deterministic order: the fixed
/// frontend names, the presence of `LAND_REST_BUNDLE_MANIFEST` (mode switch
/// only; its path carries the per-build id), and every `Tier*` value the
/// Astro config mirrors into `import.meta.env`.
fn Env_Factors(Env: &BBTreeMap<String, String>) -> Vec<(String, String)> {
	let mut Out: Vec<(String, String)> = Vec::new();

	for Name in Env_Names() {
		Out.push((
			Name.to_string(),
			Env.get(Name).cloned().unwrap_or_else(|| String::from("<unset>")),
		));
	}

	Out.push((
		String::from("LAND_REST_BUNDLE_MANIFEST"),
		match Env
			.get("LAND_REST_BUNDLE_MANIFEST")
			.map(|Value| !Value.trim().is_empty())
			.unwrap_or(false)
		{
			true => String::from("<set>"),

			false => String::from("<unset>"),
		},
	));

	for (Name, Value) in Env {
		if Name.starts_with("Tier") {
			Out.push((Name.clone(), Value.clone()));
		}
	}

	Out
}

/// Directories under `Element/Sky` that are generated, installed, tool or
/// test trees rather than frontend source inputs.
fn Sky_Excluded(Name: &str) -> bool {
	matches!(
		Name,
		"Target"
			| "node_modules"
			| ".astro"
			| ".turbo"
			| ".git"
			| "Test"
			| "Documentation"
	) || Name.starts_with("Target.")
}

/// Test trees are not source inputs of the Wind configuration module.
fn Test_Excluded(Name: &str) -> bool { Name == "Test" || Name == "Tests" }

/// Nothing under `Element/Worker/Target` is excluded.
fn Never_Excluded(_: &str) -> bool { false }

/// SHA-256 over the sorted relative path and content digest of every file
/// under `Root`, skipping excluded directory names. A missing root still
/// contributes its label and a `missing` marker so it differs from an empty
/// tree. Paths are normalized to forward slashes so the digest is the same on
/// Windows and POSIX checkouts.
fn Hash_Tree<F: Fn(&str) -> bool>(
	Material: &mut Vec<u8>,

	Label: &str,

	Root: &std::path::Path,

	Excluded: &F,
) -> Option<()> {
	Material.extend_from_slice(b"tree\0");

	Material.extend_from_slice(Label.as_bytes());

	Material.push(0);

	if !Root.is_dir() {
		Material.extend_from_slice(b"missing\n");

		return Some(());
	}

	let mut Files: Vec<String> = Vec::new();

	Collect(Root, Root, Excluded, &mut Files);

	Files.sort();

	for Rel in &Files {
		let (Digest, _) = Hosted::Digest::Stream::Read(&Root.join(Rel)).ok()?;

		Material.extend_from_slice(Rel.as_bytes());

		Material.push(0);

		Material.extend_from_slice(Digest.as_bytes());

		Material.push(b'\n');
	}

	Some(())
}

/// Collect file paths relative to `Root`, skipping excluded directory names.
fn Collect<F: Fn(&str) -> bool>(
	Root: &std::path::Path,

	Dir: &std::path::Path,

	Excluded: &F,

	Out: &mut Vec<String>,
) {
	for Path in Hosted::Walk::Entries::Fn(Dir) {
		let Name = Path
			.file_name()
			.map(|Each| Each.to_string_lossy())
			.unwrap_or_default();

		let Is_Directory = std::fs::symlink_metadata(&Path)
			.map(|Meta| Meta.is_dir())
			.unwrap_or(false);

		if Is_Directory {
			if Excluded(&Name) {
				continue;
			}

			Collect(Root, &Path, Excluded, Out);
		} else if let Some(Rel) = Hosted::Path::Relative::Fn(Root, &Path) {
			Out.push(Rel);
		}
	}
}

use bbtree::unsync::BBTreeMap;
