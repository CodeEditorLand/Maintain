//! # Build::Driver::CLI::Environment::Test_Build: the explicit upstream-test build axis
//!
//! ## Contract
//!
//! - `Read(Env) -> Result<Contract, String>`: reads the effective
//!   `LandTestMode`, `LandTestRoots` and `LandTestHarness` values.
//!   `LandTestMode` is the single gate (`1`, `on`, `true` or `yes` after
//!   trimming and ASCII lower-casing); anything else is `Contract::Disabled`.
//!   When enabled, `LandTestRoots` is comma-separated, trimmed, de-duplicated
//!   and defaulted to `vs/base/test/common`; the full-suite selectors `all` and
//!   `unit` normalize to `all` exactly as Rest's `Test::Gate::Roots` accepts
//!   them. `LandTestHarness` defaults to the `Sky/Source/Workbench/TestHarness`
//!   directory.
//! - `Resolve(Profile, Release, Env) -> Result<Contract, String>`: as `Read`,
//!   and refuses an enabled axis for a production/release profile or
//!   `NODE_ENV=production` (mechanism: `Err(String)`).
//! - `Apply(Axis, Environment)`: publishes the normalized values into the
//!   resolved build environment: `LandTestMode=1|0`, and when enabled
//!   `LandTestRoots` and `LandTestHarness`. Explicit profile/caller values are
//!   the values normalized; they are not replaced by defaults.
//! - `Publish(Profile, Release, Environment) -> Result<Contract, String>`:
//!   resolves against the process ambient environment with the resolved
//!   `Environment` overriding it, then applies the normalized values.
//! - `Identity(Environment) -> Result<String, String>`: the canonical test
//!   identity from the effective environment (`product` when disabled, a digest
//!   over mode + roots + harness path + the SHA-256 of every staged harness
//!   asset + the SHA-256 of the workspace lockfile when enabled), so editing a
//!   harness file or changing a test-only dependency pin invalidates every
//!   cache keyed on the identity.
//! - `MUST` be compile-time opt-in: the whole axis is inert unless Maintain is
//!   built with the off-by-default `TestStage` Cargo feature. Without it `Read`
//!   answers `Contract::Disabled` for a normal environment and refuses an
//!   ambient `LandTestMode=1` naming the rebuild command, so a default binary
//!   never enables test staging, never publishes `LandTestMode=1` and never
//!   keys a cache on a test identity.
//!
//! ## Limits
//!
//! - Rest still reads its own process environment (`Test::Gate`); Maintain
//!   enforces the axis by publishing normalized values to the Rest producer and
//!   by keying the caches it owns. Rest must also be built with its own
//!   `TestStage` Cargo feature or it refuses `LandTestMode` instead of
//!   producing a product tree.
//! - The default harness path uses Maintain's compile-time manifest directory,
//!   matching Rest's default when both are built from the same checkout; a
//!   relocated binary needs an explicit `LandTestHarness`.
//!
//! Because: upstream-test staging is an explicit build dimension, not an
//! ambient Rest-only switch: a product build must never reuse a test-staged
//! Rest tree (or the frontend/bundle materialized from it), and a test build
//! must not silently reuse a product tree.

/// Whether this Maintain binary was compiled with the opt-in test-build axis.
pub(crate) const ENABLED:bool = cfg!(feature = "TestStage");

/// The default upstream test root, mirrored from Rest's `Test::Gate::Roots`.
pub(crate) const DEFAULT_ROOTS:&str = "vs/base/test/common";

/// The default harness directory, relative to the Land root, mirrored from
/// Rest's `Test::Stage::Harness::Source`.
const DEFAULT_HARNESS_REL:&str = "Sky/Source/Workbench/TestHarness";

/// The harness files Rest stages, mirrored from Rest's
/// `Test::Stage::Harness::Files`. Only these files are hashed into the test
/// identity; a README or self-test in the harness directory is not staged and
/// does not invalidate a build.
pub(crate) const HARNESS_FILES:&[&str] = &[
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

/// The identity of a product (test-disabled) build.
pub(crate) const PRODUCT_IDENTITY:&str = "product";

/// The resolved test-build axis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Contract {

	/// Upstream test staging is off.
	Disabled,

	/// Upstream test staging is on with the normalized selection.
	Enabled(Descriptor),
}

/// The normalized enabled selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Descriptor {

	/// Normalized upstream test roots, in selection order.
	pub(crate) Roots:Vec<String>,

	/// Normalized harness directory passed as `LandTestHarness`.
	pub(crate) Harness:String,
}

impl Contract {

	/// Whether test staging is enabled.
	pub(crate) fn Is_Enabled(&self) -> bool {
		matches!(self, Contract::Enabled(_))
	}

	/// Canonical identity included in every reuse key that can suppress
	/// materialization.
	pub(crate) fn Identity(&self) -> String {
		match self {
			Contract::Disabled => PRODUCT_IDENTITY.to_string(),

			Contract::Enabled(Test) => {
				let Harness = match Test.Harness == Default_Harness_Path() {
					true => format!("default:{DEFAULT_HARNESS_REL}"),

					false => Test.Harness.clone(),
				};

				let Canonical = format!(
					"enabled\nroots={}\nharness={Harness}\nharness-digest={}\n\
					 deps={}\n",
					Test.Roots.join(","),

					Harness_Digest(&Test.Harness),

					Dependency_Digest()
				);

				format!(
					"test-{}",

					Hosted::Digest::Bytes::Fn(Canonical.as_bytes())
				)
			},
		}
	}
}

/// The effective environment: process ambient values with the resolved
/// `Environment` pairs overriding them, matching `Command::envs` inheritance.
pub(crate) fn Effective(
	Environment:&BBTreeMap<String, String>,
) -> BBTreeMap<String, String> {

	let mut Out:BBTreeMap<String, String> =
		Hosted::Environment::Read::Vars().into_iter().collect();

	for (Key, Value) in Environment {
		Out.insert(Key.clone(), Value.clone());
	}

	Out
}

/// Read and normalize the test-build contract from an effective environment.
pub(crate) fn Read(Env:&BBTreeMap<String, String>) -> Result<Contract, String> {

	let Mode = Env
		.get("LandTestMode")
		.map(|Value| Value.trim().to_ascii_lowercase())
		.unwrap_or_default();

	if !ENABLED {
		if matches!(Mode.as_str(), "1" | "on" | "true" | "yes") {
			return Err(String::from(
				"LandTestMode: this Maintain binary was built without the \
				 TestStage feature; rebuild Maintain with `cargo build -p \
				 Maintain --features TestStage` for a test build",
			));
		}

		return Ok(Contract::Disabled);
	}

	if !matches!(Mode.as_str(), "1" | "on" | "true" | "yes") {
		return Ok(Contract::Disabled);
	}

	let Raw_Roots = Env.get("LandTestRoots").map(String::as_str).unwrap_or("");

	let Selected = match Raw_Roots.trim().is_empty() {
		true => DEFAULT_ROOTS,

		false => Raw_Roots.trim(),
	};

	let mut Roots:Vec<String> = Vec::new();

	let Lower = Selected.to_ascii_lowercase();

	if Lower == "all" || Lower == "unit" {
		// The canonical full-suite selector: Rest expands it over every
		// upstream test directory. Keep the normalized spelling so the
		// identity and the published `LandTestRoots` are stable.
		Roots.push(String::from("all"));
	} else {
		for Each in Selected.split(',') {
			let Root = Each.trim().trim_end_matches('/');

			if Root.is_empty() {
				continue;
			}

			Validate_Root(Root)?;

			if !Roots.iter().any(|Seen| Seen == Root) {
				Roots.push(Root.to_string());
			}
		}
	}

	if Roots.is_empty() {
		return Err(String::from(
			"LandTestRoots selected no test root; use comma-separated \
			 `vs/.../test/...` directories",
		));
	}

	Ok(Contract::Enabled(Descriptor {
		Roots,
		Harness:match Env
			.get("LandTestHarness")
			.map(|Value| Value.trim())
			.filter(|Value| !Value.is_empty())

		{
			Some(Value) => Normalize_Harness(Value),

			None => Default_Harness_Path(),
		},
	}))
}

/// Resolve the axis for one build, refusing an enabled test selection for a
/// release/production profile or `NODE_ENV=production`.
pub(crate) fn Resolve(
	Profile:&str,

	Release:bool,

	Env:&BBTreeMap<String, String>,
) -> Result<Contract, String> {

	let Axis = Read(Env)?;

	if Axis.Is_Enabled() && Production(Profile, Release, Env) {
		return Err(format!(
			"LandTestMode: refused for release/production build (profile \
			 `{Profile}`, Release={Release}); upstream test staging is only \
			 available for debug/test profiles. Unset LandTestMode or build a \
			 debug profile."
		));
	}

	Ok(Axis)
}

/// Publish the normalized test variables into the resolved build environment,
/// preserving explicit profile/caller values as the values normalized.
pub(crate) fn Apply(
	Axis:&Contract,

	Environment:&mut BBTreeMap<String, String>,
) {

	match Axis {
		Contract::Disabled => {
			Environment.insert(String::from("LandTestMode"), String::from("0"));
		},

		Contract::Enabled(Test) => {
			Environment.insert(String::from("LandTestMode"), String::from("1"));

			Environment
				.insert(String::from("LandTestRoots"), Test.Roots.join(","));

			Environment
				.insert(String::from("LandTestHarness"), Test.Harness.clone());
		},
	}
}

/// Resolve the axis against the process ambient environment with `Environment`
/// overriding it, then publish the normalized values into `Environment`.
pub(crate) fn Publish(
	Profile:&str,

	Release:bool,

	Environment:&mut BBTreeMap<String, String>,
) -> Result<Contract, String> {

	let Axis = Resolve(Profile, Release, &Effective(Environment))?;

	Apply(&Axis, Environment);

	Ok(Axis)
}

/// The canonical test identity from the effective environment.
pub(crate) fn Identity(
	Environment:&BBTreeMap<String, String>,
) -> Result<String, String> {

	Ok(Read(&Effective(Environment))?.Identity())
}

/// Whether the profile or resolved environment is production/release,
/// mirroring `Build::Contract::Decision::Resolve`.
fn Production(
	Profile:&str,

	Release:bool,

	Env:&BBTreeMap<String, String>,
) -> bool {

	Release
		|| crate::Configuration::Profile::Kind::Is_Release(
			Profile,

			Env.get("NODE_ENV").map(String::as_str),
		)
}

/// Refuses a root that is not a relative `vs/...` directory containing a test
/// segment, mirroring Rest's `Test::Gate::Roots::Validate`.
fn Validate_Root(Root:&str) -> Result<(), String> {

	let Segments:Vec<&str> = Root.split('/').collect();

	if !(Root.starts_with("vs/")
		&& !Root.contains('\\')
		&& !Root.contains(':')
		&& !Segments
			.iter()
			.any(|Each| Each.is_empty() || *Each == "." || *Each == "..")
		&& Segments.iter().any(|Each| *Each == "test" || *Each == "tests"))

	{
		return Err(format!(
			"LandTestRoots: refused root `{Root}`: expected a relative `vs/...` \
			 directory with a `test` or `tests` segment and no `..`"
		));
	}

	Ok(())
}

/// Normalize an explicit harness path for identity and publication.
fn Normalize_Harness(Raw:&str) -> String {

	let Normalized = Hosted::Path::Slash::Fn(Raw.trim());

	let Trimmed = Normalized.trim_end_matches('/');

	match Trimmed.is_empty()

		|| (Trimmed.len() == 2 && Trimmed.as_bytes()[1] == b':')

	{
		true => Normalized,

		false => Trimmed.to_string(),
	}
}

/// The default harness directory Rest uses, made absolute from Maintain's
/// compile-time manifest directory and canonicalized when it exists.
fn Default_Harness_Path() -> String {

	let Candidate = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("..")
		.join(DEFAULT_HARNESS_REL);

	match dunce::canonicalize(&Candidate) {
		Ok(Canonical) => Hosted::Path::Slash::Fn(&Canonical.to_string_lossy()),

		Err(_) => Hosted::Path::Slash::Fn(&Candidate.to_string_lossy()),
	}
}

/// Content digest of the staged harness assets under `Harness`: SHA-256 over
/// each `HARNESS_FILES` entry's bytes (a missing file contributes `missing`),
/// so editing a runner/bridge/vendor asset changes the test identity and
/// invalidates the Rest tree marker, frontend and bundle caches.
fn Harness_Digest(Harness:&str) -> String {

	let Root = std::path::Path::new(Harness);

	let mut Material:Vec<u8> = Vec::new();

	Material.extend_from_slice(b"land-test-harness/1\0");

	for Name in HARNESS_FILES {
		Material.extend_from_slice(Name.as_bytes());

		Material.push(0);

		match Hosted::Digest::Stream::Read(&Root.join(Name)) {
			Ok((Digest, _)) => {
				Material.extend_from_slice(Digest.as_bytes());
			},

			Err(_) => {
				Material.extend_from_slice(b"missing");
			},
		}

		Material.push(b'\n');
	}

	Hosted::Digest::Bytes::Fn(&Material)
}

/// SHA-256 of the workspace lockfile: the pnpm store copies of the test-only
/// packages are chosen from it, so a changed pin (for example a new
/// `@vscode/diff` or `jschardet` version) must invalidate a test-staged Rest
/// tree even when no Rest or harness source changed.
fn Dependency_Digest() -> String {

	let At = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../pnpm-lock.yaml");

	match Hosted::Digest::Stream::Read(&At) {
		Ok((Digest, _)) => Digest,

		Err(_) => String::from("missing"),
	}
}

#[cfg(all(test, feature = "TestStage"))]
mod Tests {
	use bbtree::unsync::BBTreeMap;

	use super::*;

	fn Env(Pairs:&[(&str, &str)]) -> BBTreeMap<String, String> {
		Pairs
			.iter()
			.map(|(Key, Value)| ((*Key).to_string(), (*Value).to_string()))
			.collect()
	}

	#[test]
	fn Disabled_And_Enabled_Identities_Differ() {
		let Off = Read(&Env(&[])).expect("disabled");

		assert_eq!(Contract::Disabled, Off);

		assert_eq!(PRODUCT_IDENTITY, Off.Identity());

		assert!(!Off.Is_Enabled());

		let On = Read(&Env(&[("LandTestMode", " YES ")])).expect("enabled");

		let Contract::Enabled(Test) = &On else {
			panic!("expected enabled");
		};

		assert!(On.Is_Enabled());

		assert_eq!(vec![DEFAULT_ROOTS.to_string()], Test.Roots);

		assert_eq!(Default_Harness_Path(), Test.Harness);

		assert_ne!(Off.Identity(), On.Identity());

		for Value in ["1", "on", "true", "yes", "TRUE"] {
			assert!(
				Read(&Env(&[("LandTestMode", Value)])).unwrap().Is_Enabled()
			);
		}

		for Value in ["", "0", "off", "false", "no", "enabled"] {
			assert_eq!(
				Contract::Disabled,

				Read(&Env(&[("LandTestMode", Value)])).unwrap()
			);
		}
	}

	#[test]
	fn Roots_And_Harness_Changes_Alter_Identity() {
		let Base = Read(&Env(&[("LandTestMode", "1")])).unwrap();

		let Roots = Read(&Env(&[
			("LandTestMode", "1"),

			("LandTestRoots", "vs/base/test/common, vs/editor/test/common/"),
		]))
		.unwrap();

		assert_ne!(Base.Identity(), Roots.Identity());

		let Contract::Enabled(Selected) = &Roots else {
			panic!("expected enabled");
		};

		assert_eq!(
			vec![
				"vs/base/test/common".to_string(),

				"vs/editor/test/common".to_string()
			],

			Selected.Roots
		);

		let Harness = Read(&Env(&[
			("LandTestMode", "1"),

			("LandTestHarness", "Custom/Harness/"),
		]))
		.unwrap();

		assert_ne!(Base.Identity(), Harness.Identity());

		let Contract::Enabled(Custom) = &Harness else {
			panic!("expected enabled");
		};

		assert_eq!("Custom/Harness", Custom.Harness);
	}

	#[test]
	fn Default_Roots_And_Harness_Are_Stable() {
		let Default_Harness = Default_Harness_Path();

		let Blank = Read(&Env(&[
			("LandTestMode", "1"),

			("LandTestRoots", "   "),

			("LandTestHarness", " "),
		]))
		.unwrap();

		let Explicit = Read(&Env(&[
			("LandTestMode", "1"),

			("LandTestRoots", DEFAULT_ROOTS),

			("LandTestHarness", Default_Harness.as_str()),
		]))
		.unwrap();

		assert_eq!(Blank, Explicit);

		assert_eq!(Blank.Identity(), Explicit.Identity());

		let Contract::Enabled(Selected) = &Blank else {
			panic!("expected enabled");
		};

		assert_eq!(vec![DEFAULT_ROOTS.to_string()], Selected.Roots);
	}

	#[test]
	fn Production_And_Release_Refuse_Enabled_Test_Mode() {
		let On = Env(&[("LandTestMode", "1")]);

		assert!(Resolve("Production", false, &On).is_err());

		assert!(Resolve("release-full", false, &On).is_err());

		assert!(Resolve("debug", true, &On).is_err());

		assert!(
			Resolve(
				"debug",

				false,

				&Env(&[("LandTestMode", "1"), ("NODE_ENV", "production")])
			)
			.is_err()
		);

		// Debug/test profiles stay allowed when not release.
		assert!(Resolve("debug", false, &On).is_ok());

		assert!(Resolve("test", false, &On).is_ok());

		// A product build is allowed and publishes the explicit off gate.
		let Off = Resolve("Production", true, &Env(&[])).expect("product");

		let mut Environment = BBTreeMap::new();

		Apply(&Off, &mut Environment);

		assert_eq!(
			Some("0"),

			Environment.get("LandTestMode").map(String::as_str)
		);

		assert!(!Environment.contains_key("LandTestRoots"));
	}

	#[test]
	fn Publish_Normalizes_And_Preserves_Explicit_Values() {
		let mut Environment = BBTreeMap::new();

		Environment.insert("LandTestMode".to_string(), "on".to_string());

		Environment.insert(
			"LandTestRoots".to_string(),

			" vs/base/test/common , vs/editor/test/common/ ".to_string(),
		);

		Environment.insert(
			"LandTestHarness".to_string(),

			"Custom\\Harness\\".to_string(),
		);

		Publish("debug", false, &mut Environment).expect("test build");

		assert_eq!(
			Some("1"),

			Environment.get("LandTestMode").map(String::as_str)
		);

		assert_eq!(
			Some("vs/base/test/common,vs/editor/test/common"),

			Environment.get("LandTestRoots").map(String::as_str)
		);

		assert_eq!(
			Some("Custom/Harness"),

			Environment.get("LandTestHarness").map(String::as_str)
		);

		// An explicit off value wins over the process ambient value and is
		// published as the normalized gate.
		let mut Off = BBTreeMap::new();

		Off.insert("LandTestMode".to_string(), "off".to_string());

		Publish("Production", true, &mut Off).expect("product build");

		assert_eq!(Some("0"), Off.get("LandTestMode").map(String::as_str));
	}

	#[test]
	fn Invalid_Roots_Are_Refused() {
		for Root in [
			"../test",

			"/vs/test",

			"vs/../test",

			"vs/base/common",

			"vs\\base\\test",
		] {
			assert!(
				Read(&Env(&[("LandTestMode", "1"), ("LandTestRoots", Root)]))
					.is_err(),

				"{Root}"
			);
		}
	}

	#[test]
	fn Full_Suite_Selector_Normalizes_Like_Rest() {
		for Value in ["all", " ALL ", "unit", "Unit"] {
			let Axis =
				Read(&Env(&[("LandTestMode", "1"), ("LandTestRoots", Value)]))
					.expect("full selector is accepted");

			let Contract::Enabled(Selected) = &Axis else {
				panic!("expected enabled for {Value}");
			};

			assert_eq!(vec!["all".to_string()], Selected.Roots, "{Value}");
		}

		let Full =
			Read(&Env(&[("LandTestMode", "1"), ("LandTestRoots", "all")]))
				.expect("all");

		let Unit =
			Read(&Env(&[("LandTestMode", "1"), ("LandTestRoots", "unit")]))
				.expect("unit");

		assert_eq!(Full.Identity(), Unit.Identity());

		assert_ne!(
			Read(&Env(&[("LandTestMode", "1")])).expect("default").Identity(),

			Full.Identity(),

			"the full-suite selector must not share the default batch identity"
		);

		let mut Environment = BBTreeMap::new();

		Apply(&Full, &mut Environment);

		assert_eq!(
			Some("all"),

			Environment.get("LandTestRoots").map(String::as_str)
		);
	}

	#[test]
	fn Harness_Content_Changes_Alter_Identity() {
		let Unique = format!(
			"land-test-build-harness-{}-{}",

			std::process::id(),

			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|Each| Each.as_nanos())
				.unwrap_or(0)
		);

		let Directory = std::env::temp_dir().join(Unique);

		std::fs::create_dir_all(Directory.join("vendor"))
			.expect("temp harness dir");

		std::fs::write(Directory.join("runner.js"), "export const v = 1;\n")
			.expect("runner");

		let Harness = Hosted::Path::Slash::Fn(&Directory.to_string_lossy());

		let Axis = Read(&Env(&[
			("LandTestMode", "1"),

			("LandTestHarness", Harness.as_str()),
		]))
		.expect("enabled");

		let Before = Axis.Identity();

		assert!(Before.starts_with("test-"));

		// A non-staged file in the harness directory does not alter identity.
		std::fs::write(Directory.join("README.md"), "notes\n").expect("readme");

		assert_eq!(Before, Axis.Identity());

		// Editing a staged asset does.
		std::fs::write(Directory.join("runner.js"), "export const v = 2;\n")
			.expect("runner v2");

		let After = Axis.Identity();

		assert_ne!(Before, After, "harness content must key the test identity");

		// A vendor asset counts too.
		std::fs::write(Directory.join("vendor/mocha.js"), "// mocha\n")
			.expect("vendor");

		assert_ne!(After, Axis.Identity());

		let _ = std::fs::remove_dir_all(&Directory);
	}

	#[test]
	fn Test_Axis_Is_Compile_Time_Gated() {
		assert!(ENABLED, "these tests only run with --features TestStage");
	}
}

use bbtree::unsync::BBTreeMap;
