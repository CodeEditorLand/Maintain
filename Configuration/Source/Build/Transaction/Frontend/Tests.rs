// Build::Transaction::Frontend::Tests: focused pure checks for the frontend
// cache

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicUsize, Ordering},
	},
	time::Duration,
};

use super::{
	Fingerprint,
	Marker::{Key_Of, Manager_Of, Marker as Record, Read, TEMP_PREFIX, Write},
	Outputs,
	Run,
	Run::{Context, Counters, Fn_With},
	Sky_Digest,
};

/// A unique scratch workspace removed on drop.
struct Temp {

	Root:PathBuf,
}

impl Temp {

	/// Create a fresh scratch workspace with the minimal frontend inputs.
	fn New(Name:&str) -> Self {
		static NEXT:AtomicUsize = AtomicUsize::new(0);

		let Root = std::env::temp_dir().join(format!(
			"land-frontend-cache-test-{}-{}-{Name}",

			std::process::id(),

			NEXT.fetch_add(1, Ordering::Relaxed)
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch root");

		let This = Self { Root };

		This.Write("Cargo.toml", "[workspace]\n");

		This.Write("Element/Sky/Source/page.astro", "page-v1\n");

		This.Write("Element/Sky/astro.config.ts", "export default {};\n");

		This.Write("Element/Sky/package.json", "{}\n");

		This.Write(
			"Element/Wind/Source/Configuration/Defines.ts",

			"export const Defines = 1;\n",
		);

		This.Write("Element/Worker/Target/Worker.js", "worker-v1\n");

		This.Write(
			"Element/Rest/Target/Microsoft/VSCode/out/vs/a.js",

			"vs-v1\n",
		);

		This.Write(
			"Element/Rest/Target/Microsoft/VSCode/extensions/ext.js",

			"ext-v1\n",
		);

		This.Write("Element/Rest/Target/Microsoft/VSCode/product.json", "{}\n");

		This.Write(
			"Element/Rest/Target/Microsoft/VSCode/extensions.manifest.json",

			"[]\n",
		);

		This.Write(
			"Element/Rest/Target/Microsoft/VSCode/node_modules.asar",

			"asar-v1\n",
		);

		This.Write(
			"Element/Rest/Target/Microsoft/VSCode/node_modules/x/index.js",

			"module-v1\n",
		);

		This.Write("Element/Sky/Target/index.html", "<html>v1</html>\n");

		This.Write("Element/Sky/Target/_astro/app.js", "console.log(1);\n");

		This.Write(
			"Element/Mountain/Target/frontend/index.html",

			"<html>v1</html>\n",
		);

		This.Write(
			"Element/Mountain/Target/frontend/Static/Application/product.json",

			"{}\n",
		);

		This.Write("Maintain.exe", "binary-v1\n");

		This
	}

	/// Absolute path under the scratch root.
	fn Path(&self, Rel:&str) -> PathBuf { self.Root.join(Rel) }

	/// Write one file under the scratch root, creating parents.
	fn Write(&self, Rel:&str, Text:&str) -> PathBuf {
		let At = self.Path(Rel);

		if let Some(Parent) = At.parent() {
			std::fs::create_dir_all(Parent).expect("parents");
		}

		std::fs::write(&At, Text).expect("write scratch file");

		At
	}

	/// The stable environment of a cacheable run.
	fn Env(&self) -> HashMap<String, String> {
		let mut Env = HashMap::new();

		Env.insert("__INCREMENT__".to_string(), "DEVELOPMENT-test".to_string());

		Env.insert("Variant".to_string(), "Full".to_string());

		Env
	}

	/// The input fingerprint of this workspace.
	fn Fingerprint(&self, Env:&HashMap<String, String>) -> Option<String> {
		Fingerprint::Fn(
			&self.Root,

			Env,

			Some(self.Path("Maintain.exe").as_path()),
		)
	}

	/// A cache context rooted at this workspace.
	fn Context(&self) -> Context {
		Context {
			Dir:self.Path("Target/build-reactor/frontend-cache"),

			Workspace:self.Root.clone(),

			Temp_Grace:Duration::from_secs(300),

			Counters:Arc::new(Counters::default()),
		}
	}
}

impl Drop for Temp {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// The fingerprint is stable across runs and across checkout roots with the
/// same relative content (Windows separators included).
#[test]
fn Fingerprint_Stable_Across_Runs_And_Roots() {

	let Left = Temp::New("stable-left");

	let Right = Temp::New("stable-right");

	let Env = Left.Env();

	let First = Fingerprint::Fn(&Left.Root, &Env, None).expect("fingerprint");

	assert_eq!(First.len(), 64);

	assert_eq!(
		Some(First.clone()),

		Fingerprint::Fn(&Left.Root, &Env, None),

		"same root, same inputs"
	);

	assert_eq!(
		Some(First),

		Fingerprint::Fn(&Right.Root, &Right.Env(), None),

		"same relative content under a different checkout root"
	);

	assert_eq!(
		Some(Left.Fingerprint(&Env).expect("fingerprint").clone()),

		Left.Fingerprint(&Env)
	);
}

/// Every frontend source, compiled Rest input, environment factor and the
/// generator binary changes the fingerprint.
#[test]
fn Fingerprint_Tracks_Source_And_Environment_Inputs() {

	let Temp = Temp::New("sensitive");

	let Env = Temp.Env();

	let mut Last = Temp.Fingerprint(&Env).expect("fingerprint");

	let mut Differs = |Name:&str, Temp:&Temp, Env:&HashMap<String, String>| {
		let Next = Temp.Fingerprint(Env).expect("fingerprint");

		assert_ne!(Last, Next, "{Name} must invalidate the fingerprint");

		Last = Next;
	};

	Temp.Write("Element/Sky/Source/page.astro", "page-v2\n");

	Differs("Sky source", &Temp, &Env);

	Temp.Write(
		"Element/Wind/Source/Configuration/Defines.ts",

		"export const Defines = 2;\n",
	);

	Differs("Wind source", &Temp, &Env);

	Temp.Write("Element/Worker/Target/Worker.js", "worker-v2\n");

	Differs("Worker target", &Temp, &Env);

	Temp.Write("Element/Rest/Target/Microsoft/VSCode/out/vs/a.js", "vs-v2\n");

	Differs("Rest out", &Temp, &Env);

	Temp.Write(
		"Element/Rest/Target/Microsoft/VSCode/node_modules/x/index.js",

		"module-v2\n",
	);

	Differs("Rest node_modules", &Temp, &Env);

	Temp.Write("Element/Sky/Source/extra.ts", "export const Extra = 1;\n");

	Differs("new Sky file", &Temp, &Env);

	let mut Other_Variant = Env.clone();

	Other_Variant.insert("Variant".to_string(), "Minimal".to_string());

	Differs("Variant env", &Temp, &Other_Variant);

	let mut Other_Tier = Env.clone();

	Other_Tier.insert("TierGraphics".to_string(), "software".to_string());

	Differs("Tier* env", &Temp, &Other_Tier);

	Temp.Write("Maintain.exe", "binary-v2-longer\n");

	Differs("generator binary", &Temp, &Env);
}

/// The explicit test-build identity changes the frontend fingerprint, and the
/// default roots are stable when blank or named explicitly.
#[cfg(feature = "TestStage")]
#[test]
fn Fingerprint_Tracks_Test_Build_Identity() {

	let Temp = Temp::New("test-axis");

	let mut Product = Temp.Env();

	Product.insert("LandTestMode".to_string(), "0".to_string());

	let Base = Temp.Fingerprint(&Product).expect("product fingerprint");

	let mut Test = Product.clone();

	Test.insert("LandTestMode".to_string(), "1".to_string());

	Test.insert("LandTestRoots".to_string(), String::new());

	Test.insert("LandTestHarness".to_string(), String::new());

	let Enabled = Temp.Fingerprint(&Test).expect("test fingerprint");

	assert_ne!(Base, Enabled, "test mode must invalidate the frontend");

	let mut Other_Roots = Test.clone();

	Other_Roots.insert(
		"LandTestRoots".to_string(),

		"vs/editor/test/common".to_string(),
	);

	assert_ne!(Enabled, Temp.Fingerprint(&Other_Roots).expect("other roots"));

	let mut Other_Harness = Test.clone();

	Other_Harness
		.insert("LandTestHarness".to_string(), "Custom/Harness".to_string());

	assert_ne!(
		Enabled,

		Temp.Fingerprint(&Other_Harness).expect("other harness")
	);

	let mut Default_Roots = Test.clone();

	Default_Roots
		.insert("LandTestRoots".to_string(), "vs/base/test/common".to_string());

	assert_eq!(
		Enabled,

		Temp.Fingerprint(&Default_Roots).expect("default roots")
	);
}

/// A time-based development `Increment` and a missing Rest tree make the stage
/// uncacheable; an explicit or production increment is stable.
#[test]
fn Fingerprint_Refuses_Volatile_And_Incomplete_Inputs() {

	let Temp = Temp::New("volatile");

	let mut Volatile = HashMap::new();

	Volatile.insert("NODE_ENV".to_string(), "development".to_string());

	assert_eq!(None, Temp.Fingerprint(&Volatile));

	let mut Production = Volatile.clone();

	Production.insert("NODE_ENV".to_string(), "production".to_string());

	assert!(Temp.Fingerprint(&Production).is_some());

	let mut Supplied = Volatile.clone();

	Supplied.insert("Increment".to_string(), "rest-digest".to_string());

	assert!(Temp.Fingerprint(&Supplied).is_some());

	// A stable environment still refuses when the compiled Rest tree is gone.
	std::fs::remove_dir_all(
		Temp.Path("Element/Rest/Target/Microsoft/VSCode/out"),
	)
	.expect("remove Rest out");

	assert_eq!(None, Temp.Fingerprint(&Temp.Env()));
}

/// The output manifest digest detects additions, removals and size changes,
/// and refuses a missing output root.
#[test]
fn Outputs_Manifest_Tracks_Presence_And_Size() {

	let Temp = Temp::New("outputs");

	let Output = Temp.Path("Element/Mountain/Target/frontend");

	let First = Outputs::Fn(&Output).expect("manifest");

	assert_eq!(First.len(), 64);

	assert_eq!(Some(First.clone()), Outputs::Fn(&Output));

	Temp.Write(
		"Element/Mountain/Target/frontend/Static/Application/extra.js",

		"extra\n",
	);

	let Added = Outputs::Fn(&Output).expect("manifest");

	assert_ne!(First, Added);

	Temp.Write(
		"Element/Mountain/Target/frontend/Static/Application/extra.js",

		"extra-longer\n",
	);

	let Resized = Outputs::Fn(&Output).expect("manifest");

	assert_ne!(Added, Resized);

	std::fs::remove_file(
		Temp.Path("Element/Mountain/Target/frontend/index.html"),
	)
	.expect("remove output");

	assert_ne!(Resized, Outputs::Fn(&Output).expect("manifest"));

	assert_eq!(None, Outputs::Fn(&Temp.Path("absent")));
}

/// The record round-trips through the shared manager and rejects stale,
/// corrupt, wrongly typed or malformed payloads.
#[test]
fn Marker_Round_Trips_And_Rejects_Malformed() {

	let Marker = Record {
		Fingerprint:"a".repeat(64),

		Sky:"b".repeat(64),

		Outputs:"-".to_string(),
	};

	let Temp = Temp::New("marker-round-trip");

	let Dir = Temp.Path("cache");

	let Grace = Duration::from_secs(300);

	let (Recorded, Pruned) = Write(&Dir, &Marker, Grace);

	assert!(Recorded);

	assert_eq!(0, Pruned);

	assert_eq!(Some(Marker.clone()), Read(&Dir, &Marker.Fingerprint));

	// Another input fingerprint is a stale slot: a miss, never a false hit.
	assert_eq!(None, Read(&Dir, &"c".repeat(64)));

	let Key = Key_Of(&Marker.Fingerprint).expect("valid key");

	let Manager = Manager_Of(&Dir, Grace);

	// Wrongly typed payload is corrupt: a miss.
	Manager
		.Write(&Key, &serde_json::json!({"Fingerprint":7}))
		.expect("write wrong type");

	assert_eq!(None, Read(&Dir, &Marker.Fingerprint));

	// Malformed value shape is rejected even though the envelope matches.
	Manager
		.Write(
			&Key,

			&Record {
				Fingerprint:Marker.Fingerprint.clone(),

				Sky:"not-hex".to_string(),

				Outputs:"-".to_string(),
			},
		)
		.expect("write bad value");

	assert_eq!(None, Read(&Dir, &Marker.Fingerprint));

	// A foreign producer at the same slot is stale.
	let Foreign = Hosted::Cache::Key::Key::Of(
		"maintain-frontend",

		"frontend",

		"other-producer",

		&Marker.Fingerprint,
	)
	.expect("foreign key");

	Manager.Write(&Foreign, &Marker).expect("write foreign");

	assert_eq!(None, Read(&Dir, &Marker.Fingerprint));
}

/// The stage runs on a miss, skips on a hit, repairs only the materialization
/// when the Sky pages are intact, and runs again when an input changes.
#[test]
fn Stage_Skips_Then_Repairs_Then_Rebuilds() {

	let Temp = Temp::New("stage");

	let Context = Temp.Context();

	let Full = AtomicUsize::new(0);

	let Materialize = AtomicUsize::new(0);

	let Env = Temp.Env();

	let Fingerprint = Temp.Fingerprint(&Env).expect("fingerprint");

	let Mutate = |Name:&str, Temp:&Temp| {
		Temp.Write(
			"Element/Mountain/Target/frontend/index.html",

			"<html>rebuilt</html>\n",
		);

		Temp.Write(
			"Element/Mountain/Target/frontend/Static/Application/product.json",

			"{}\n",
		);

		Temp.Write("Element/Sky/Target/index.html", "<html>v1</html>\n");

		let _ = Name;
	};

	let Run = |Env:&HashMap<String, String>| {
		Fn_With(
			&Context,

			&Temp.Root,

			Env,

			Some(Temp.Path("Maintain.exe").as_path()),

			|| {
				Full.fetch_add(1, Ordering::SeqCst);

				Mutate("full", &Temp);

				Ok::<(), String>(())
			},

			|| {
				Materialize.fetch_add(1, Ordering::SeqCst);

				Mutate("materialize", &Temp);

				Ok::<(), String>(())
			},
		)
	};

	assert_eq!(Ok(()), Run(&Env), "first run misses and records");

	assert_eq!(1, Full.load(Ordering::SeqCst));

	assert_eq!(0, Materialize.load(Ordering::SeqCst));

	assert!(Read(&Context.Dir, &Fingerprint).is_some());

	assert_eq!(Ok(()), Run(&Env), "second run hits");

	assert_eq!(1, Full.load(Ordering::SeqCst));

	assert_eq!(0, Materialize.load(Ordering::SeqCst));

	let Before = Context.Counters.Snapshot();

	assert_eq!(1, Before.Hits);

	assert_eq!(1, Before.Misses);

	// Lost materialized file: repair from the unchanged Sky pages.
	std::fs::remove_file(
		Temp.Path("Element/Mountain/Target/frontend/index.html"),
	)
	.expect("remove output");

	assert_eq!(Ok(()), Run(&Env), "third run repairs");

	assert_eq!(1, Full.load(Ordering::SeqCst));

	assert_eq!(1, Materialize.load(Ordering::SeqCst));

	assert!(Temp.Path("Element/Mountain/Target/frontend/index.html").is_file());

	let After_Repair = Context.Counters.Snapshot();

	assert_eq!(1, After_Repair.Repairs);

	assert_eq!(1, After_Repair.Hits);

	assert_eq!(Ok(()), Run(&Env), "fourth run hits again");

	assert_eq!(1, Full.load(Ordering::SeqCst));

	assert_eq!(1, Materialize.load(Ordering::SeqCst));

	assert_eq!(2, Context.Counters.Snapshot().Hits);

	// Changed Sky source: full rebuild.
	Temp.Write("Element/Sky/Source/page.astro", "page-v2\n");

	assert_eq!(Ok(()), Run(&Env), "fifth run misses on changed input");

	assert_eq!(2, Full.load(Ordering::SeqCst));

	assert_eq!(1, Materialize.load(Ordering::SeqCst));

	assert_eq!(2, Context.Counters.Snapshot().Misses);

	// Time-based Increment: uncacheable, always full.
	let mut Volatile = Env.clone();

	Volatile.insert("NODE_ENV".to_string(), "development".to_string());

	Volatile.remove("__INCREMENT__");

	assert_eq!(Ok(()), Run(&Volatile), "volatile run skips the cache");

	assert_eq!(3, Full.load(Ordering::SeqCst));

	assert_eq!(1, Context.Counters.Snapshot().Skips);
}

/// A failed stage returns its error unchanged and records no marker; a failed
/// repair keeps the old marker so the next run retries the repair.
#[test]
fn Stage_Propagates_Errors_Without_Recording_Failures() {

	let Temp = Temp::New("errors");

	let Context = Temp.Context();

	let Env = Temp.Env();

	let Fingerprint = Temp.Fingerprint(&Env).expect("fingerprint");

	assert_eq!(
		Err("full failed".to_string()),

		Fn_With::<String>(
			&Context,

			&Temp.Root,

			&Env,

			Some(Temp.Path("Maintain.exe").as_path()),

			|| Err("full failed".to_string()),

			|| Ok(()),
		)
	);

	assert!(Read(&Context.Dir, &Fingerprint).is_none());

	assert_eq!(
		Ok(()),

		Fn_With::<String>(
			&Context,

			&Temp.Root,

			&Env,

			Some(Temp.Path("Maintain.exe").as_path()),

			|| Ok(()),

			|| Ok(()),
		)
	);

	assert!(Read(&Context.Dir, &Fingerprint).is_some());

	std::fs::remove_file(
		Temp.Path("Element/Mountain/Target/frontend/index.html"),
	)
	.expect("remove output");

	let Full = AtomicUsize::new(0);

	assert_eq!(
		Err("materialize failed".to_string()),

		Fn_With::<String>(
			&Context,

			&Temp.Root,

			&Env,

			Some(Temp.Path("Maintain.exe").as_path()),

			|| {
				Full.fetch_add(1, Ordering::SeqCst);

				Ok(())
			},

			|| Err("materialize failed".to_string()),
		)
	);

	assert_eq!(0, Full.load(Ordering::SeqCst), "repair must not rebuild");

	// The marker still names the old outputs, so the next run repairs again.
	let Outcome = Fn_With::<String>(
		&Context,

		&Temp.Root,

		&Env,

		Some(Temp.Path("Maintain.exe").as_path()),

		|| {
			Full.fetch_add(1, Ordering::SeqCst);

			Ok(())
		},

		|| {
			Temp.Write(
				"Element/Mountain/Target/frontend/index.html",

				"<html>v1</html>\n",
			);

			Ok(())
		},
	);

	assert_eq!(Ok(()), Outcome);

	assert_eq!(0, Full.load(Ordering::SeqCst));
}

/// Marker writes prune only this cache's own temp files older than the grace
/// period; unknown files and young temp files are left alone.
#[test]
fn Marker_Write_Prunes_Only_Stale_Temps() {

	let Temp = Temp::New("hygiene");

	let Dir = Temp.Path("cache");

	std::fs::create_dir_all(&Dir).expect("cache dir");

	let Stale = Dir.join(format!("{}stale", TEMP_PREFIX));

	let Young = Dir.join(format!("{}young", TEMP_PREFIX));

	let Unknown = Dir.join("other.tmp");

	std::fs::write(&Stale, "stale").expect("stale temp");

	std::fs::write(&Young, "young").expect("young temp");

	std::fs::write(&Unknown, "other").expect("unknown file");

	std::fs::OpenOptions::new()
		.write(true)
		.open(&Stale)
		.expect("open")
		.set_modified(std::time::SystemTime::now() - Duration::from_secs(600))
		.expect("age temp");

	let Marker = Record {
		Fingerprint:"a".repeat(64),

		Sky:"b".repeat(64),

		Outputs:"c".repeat(64),
	};

	let (Recorded, Pruned) = Write(&Dir, &Marker, Duration::from_secs(300));

	assert!(Recorded);

	assert_eq!(1, Pruned);

	assert!(!Stale.exists());

	assert!(Young.exists());

	assert!(Unknown.exists());

	assert_eq!(Some(Marker), Read(&Dir, &"a".repeat(64)));
}

/// The Sky pages digest tracks content and rejects an absent or empty tree.
#[test]
fn Sky_Digest_Tracks_Content() {

	let Temp = Temp::New("sky");

	let Sky = Temp.Path("Element/Sky/Target");

	let First = Sky_Digest::Fn(&Sky).expect("digest");

	assert_eq!(Some(First.clone()), Sky_Digest::Fn(&Sky));

	Temp.Write("Element/Sky/Target/_astro/app.js", "console.log(2);\n");

	assert_ne!(First, Sky_Digest::Fn(&Sky).expect("digest"));

	assert_eq!(None, Sky_Digest::Fn(&Temp.Path("absent")));
}

/// `Run` with the reactor build flag unset calls the full stage directly.
#[test]
fn Disabled_Run_Calls_Full_Without_Cache() {

	if !matches!(
		std::env::var("LAND_REACTOR_BUILD")
			.ok()
			.as_deref()
			.map(str::trim)
			.map(str::to_ascii_lowercase)
			.as_deref(),

		Some("0" | "false" | "off" | "no" | "disabled")
	) {
		return;
	}

	let Temp = Temp::New("disabled");

	let Full = AtomicUsize::new(0);

	let Env = Temp.Env();

	assert_eq!(
		Ok(()),

		Run::Fn(
			&Temp.Root,

			&Env,

			Some(Temp.Path("Maintain.exe").as_path()),

			|| {
				Full.fetch_add(1, Ordering::SeqCst);

				Ok::<(), String>(())
			},

			|| Ok::<(), String>(()),
		)
	);

	assert_eq!(1, Full.load(Ordering::SeqCst));

	assert!(!Temp.Path("Target/build-reactor/frontend-cache").exists());
}
