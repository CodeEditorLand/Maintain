// Build::Transaction::Frontend::Tests: focused pure checks for the frontend
// cache

use std::{
	path::{
		Path,
		PathBuf,
	},
	sync::{
		Arc,
		atomic::{
			AtomicUsize,
			Ordering,
		},
	},
	time::Duration,
};

use bbtree::unsync::BBTreeMap;

use super::{
	Fingerprint,
	Marker::{
		Collect,
		Key_Of,
		Lease,
		Manager_Of,
		Marker as Record,
		Read,
		TEMP_PREFIX,
		Write,
	},
	Outputs,
	Run,
	Run::{
		Context,
		Counters,
		Fn_With,
	},
	Sky_Digest,
};

/// One recorded Sky page row with the SHA-256 of `Bytes`.
fn Sky_Row(At:&str, Bytes:&[u8]) -> Hosted::Stage::Cache::Output {

	Hosted::Stage::Cache::Output {
		At:At.to_string(),

		Digest:Hosted::Digest::Bytes::Fn(Bytes),
	}
}

/// A valid marker for `Fingerprint` whose Sky rows hash to its recorded Sky
/// digest.
fn Marker_Of(
	Fingerprint:&str,

	Rows:Vec<Hosted::Stage::Cache::Output>,

	Outputs:&str,
) -> Record {

	let Sky = match Rows.is_empty() {
		true => String::from("-"),

		false => Sky_Digest::From_Rows(&Rows),
	};

	Record {
		Fingerprint:Fingerprint.to_string(),

		Sky,

		Outputs:Outputs.to_string(),

		Sky_Files:Rows,
	}
}

/// A cache context rooted at an explicit cache directory and workspace.
fn Context_At(Dir:&Path, Workspace:&Path) -> Context {

	Context {
		Dir:Dir.to_path_buf(),

		Workspace:Workspace.to_path_buf(),

		Temp_Grace:Duration::from_secs(300),

		Counters:Arc::new(Counters::default()),
	}
}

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
	fn Env(&self) -> BBTreeMap<String, String> {
		let mut Env = BBTreeMap::new();

		Env.insert("__INCREMENT__".to_string(), "DEVELOPMENT-test".to_string());

		Env.insert("Variant".to_string(), "Full".to_string());

		Env
	}

	/// The input fingerprint of this workspace.
	fn Fingerprint(&self, Env:&BBTreeMap<String, String>) -> Option<String> {
		Fingerprint::Fn(
			&self.Root,

			Env,

			Some(self.Path("Maintain.exe").as_path()),
		)
	}

	/// A cache context rooted at this workspace.
	fn Context(&self) -> Context {
		Context_At(
			&self.Path("Target/build-reactor/frontend-cache"),

			&self.Root,
		)
	}
}

/// Remove the built Sky pages and materialized frontend of a worktree.
fn Clear_Built(Temp:&Temp) {

	let _ = std::fs::remove_dir_all(Temp.Path("Element/Sky/Target"));

	let _ =
		std::fs::remove_dir_all(Temp.Path("Element/Mountain/Target/frontend"));
}

/// Recreate the built Sky pages and materialized frontend of a worktree with
/// the stable fixture content.
fn Rebuild_Built(Temp:&Temp) {

	Temp.Write("Element/Sky/Target/index.html", "<html>v1</html>\n");

	Temp.Write("Element/Sky/Target/_astro/app.js", "console.log(1);\n");

	Temp.Write(
		"Element/Mountain/Target/frontend/index.html",

		"<html>v1</html>\n",
	);

	Temp.Write(
		"Element/Mountain/Target/frontend/Static/Application/product.json",

		"{}\n",
	);
}

/// Run the stage with a shared cache context and deterministic closures: `Full`
/// rebuilds the fixture trees, `Materialize` rewrites only the frontend.
fn Run_Stage(
	Context:&Context,

	Temp:&Temp,

	Env:&BBTreeMap<String, String>,

	Full:&AtomicUsize,

	Materialize:&AtomicUsize,
) -> Result<(), String> {

	Fn_With(
		Context,

		&Temp.Root,

		Env,

		None,

		|| {
			Full.fetch_add(1, Ordering::SeqCst);

			Rebuild_Built(Temp);

			Ok::<(), String>(())
		},

		|| {
			Materialize.fetch_add(1, Ordering::SeqCst);

			Temp.Write(
				"Element/Mountain/Target/frontend/index.html",

				"<html>v1</html>\n",
			);

			Temp.Write(
				"Element/Mountain/Target/frontend/Static/Application/product.json",

				"{}\n",
			);

			Ok::<(), String>(())
		},
	)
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

/// Every frontend source, compiled Rest input and environment factor changes
/// the fingerprint; rebuilding the generator binary with unchanged semantics
/// does not.
#[test]
fn Fingerprint_Tracks_Source_And_Environment_Inputs() {

	let Temp = Temp::New("sensitive");

	let Env = Temp.Env();

	let mut Last = Temp.Fingerprint(&Env).expect("fingerprint");

	let mut Differs =
		|Name:&str, Temp:&Temp, Env:&BBTreeMap<String, String>| {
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

	// Rebuilding the generator binary with unchanged generator semantics keeps
	// the semantic identity stable; only the semantic generator version moves
	// it.
	let Before_Binary = Temp.Fingerprint(&Env).expect("fingerprint");

	Temp.Write("Maintain.exe", "binary-v2-longer\n");

	assert_eq!(
		Before_Binary,

		Temp.Fingerprint(&Env).expect("fingerprint"),

		"a generator binary rebuild must not invalidate the semantic identity"
	);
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

	let mut Volatile = BBTreeMap::new();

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

	let Rows = vec![Sky_Row("index.html", b"<html>v1</html>\n")];

	let Marker = Marker_Of(&"a".repeat(64), Rows.clone(), "-");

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

				Sky_Files:Vec::new(),
			},
		)
		.expect("write bad value");

	assert_eq!(None, Read(&Dir, &Marker.Fingerprint));

	// A canonical Sky digest with no rows is incomplete.
	Manager
		.Write(&Key, &Record { Sky_Files:Vec::new(), ..Marker.clone() })
		.expect("write incomplete sky rows");

	assert_eq!(None, Read(&Dir, &Marker.Fingerprint));

	// Rows that do not hash to the recorded Sky digest are rejected.
	Manager
		.Write(
			&Key,

			&Record {
				Sky:"c".repeat(64),

				Sky_Files:Rows.clone(),

				..Marker.clone()
			},
		)
		.expect("write tampered sky digest");

	assert_eq!(None, Read(&Dir, &Marker.Fingerprint));

	// Duplicate Sky rows are rejected.
	Manager
		.Write(
			&Key,

			&Record {
				Sky:Sky_Digest::From_Rows(&[Rows[0].clone(), Rows[0].clone()]),

				Sky_Files:vec![Rows[0].clone(), Rows[0].clone()],

				..Marker.clone()
			},
		)
		.expect("write duplicate sky rows");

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

	let Run = |Env:&BBTreeMap<String, String>| {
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

	let Marker = Marker_Of(&"a".repeat(64), Vec::new(), &"c".repeat(64));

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

	let Rows = vec![
		Sky_Row("_astro/app.js", b"console.log(1);\n"),

		Sky_Row("index.html", b"<html>v1</html>\n"),
	];

	assert_eq!(First, Sky_Digest::From_Rows(&Rows));

	assert_eq!(
		vec!["_astro/app.js".to_string(), "index.html".to_string()],

		Sky_Digest::Relative_Files(&Sky)
	);

	Temp.Write("Element/Sky/Target/_astro/app.js", "console.log(2);\n");

	assert_ne!(First, Sky_Digest::Fn(&Sky).expect("digest"));

	assert_eq!(None, Sky_Digest::Fn(&Temp.Path("absent")));
}

/// A shared frontend marker restores missing Sky pages into another worktree
/// from verified objects and takes the existing Materialize repair path.
#[test]
fn Stage_Restores_Sky_Pages_And_Repairs_From_Shared_Cache() {

	let First = Temp::New("restore-first");

	let Second = Temp::New("restore-second");

	let Env = First.Env();

	let Shared = First.Path("SharedCache");

	let First_Context = Context_At(&Shared, &First.Root);

	let Second_Context = Context_At(&Shared, &Second.Root);

	let First_Full = AtomicUsize::new(0);

	let First_Materialize = AtomicUsize::new(0);

	assert_eq!(
		Ok(()),

		Run_Stage(
			&First_Context,

			&First,

			&Env,

			&First_Full,

			&First_Materialize
		)
	);

	assert_eq!(1, First_Full.load(Ordering::SeqCst));

	let Fingerprint =
		Fingerprint::Fn(&First.Root, &Env, None).expect("fingerprint");

	assert_eq!(
		Some(Fingerprint.clone()),

		Fingerprint::Fn(&Second.Root, &Env, None)
	);

	let Seen = Read(&Shared, &Fingerprint).expect("recorded marker");

	assert_ne!("-", Seen.Sky.as_str());

	assert_eq!(2, Seen.Sky_Files.len());

	Clear_Built(&Second);

	let Second_Full = AtomicUsize::new(0);

	let Second_Materialize = AtomicUsize::new(0);

	assert_eq!(
		Ok(()),

		Run_Stage(
			&Second_Context,

			&Second,

			&Env,

			&Second_Full,

			&Second_Materialize
		)
	);

	assert_eq!(0, Second_Full.load(Ordering::SeqCst));

	assert_eq!(1, Second_Materialize.load(Ordering::SeqCst));

	assert_eq!(
		Some(Seen.Sky.clone()),

		Sky_Digest::Fn(&Second.Path("Element/Sky/Target"))
	);

	assert_eq!(
		"<html>v1</html>\n",

		std::fs::read_to_string(Second.Path("Element/Sky/Target/index.html"))
			.expect("restored index")
	);

	assert_eq!(
		"console.log(1);\n",

		std::fs::read_to_string(
			Second.Path("Element/Sky/Target/_astro/app.js")
		)
		.expect("restored app")
	);

	let After = Second_Context.Counters.Snapshot();

	assert_eq!(1, After.Repairs);

	assert_eq!(0, After.Hits);

	assert_eq!(0, After.Misses);

	assert_eq!(
		Ok(()),

		Run_Stage(
			&Second_Context,

			&Second,

			&Env,

			&Second_Full,

			&Second_Materialize
		)
	);

	assert_eq!(0, Second_Full.load(Ordering::SeqCst));

	assert_eq!(1, Second_Materialize.load(Ordering::SeqCst));

	assert_eq!(1, Second_Context.Counters.Snapshot().Hits);
}

/// Corrupt or missing Sky objects are rejected and fall through to Full, which
/// re-records and heals the archive.
#[test]
fn Stage_Rejects_Corrupt_And_Missing_Sky_Objects() {

	let First = Temp::New("corrupt-first");

	let Second = Temp::New("corrupt-second");

	let Env = First.Env();

	let Shared = First.Path("SharedCache");

	let First_Context = Context_At(&Shared, &First.Root);

	let Second_Context = Context_At(&Shared, &Second.Root);

	assert_eq!(
		Ok(()),

		Run_Stage(
			&First_Context,

			&First,

			&Env,

			&AtomicUsize::new(0),

			&AtomicUsize::new(0)
		)
	);

	let Fingerprint =
		Fingerprint::Fn(&First.Root, &Env, None).expect("fingerprint");

	let Seen = Read(&Shared, &Fingerprint).expect("marker");

	let App = Seen
		.Sky_Files
		.iter()
		.find(|Each| Each.At == "_astro/app.js")
		.expect("app row")
		.clone();

	let App_Object = Shared.join("objects").join(&App.Digest);

	assert!(App_Object.is_file());

	std::fs::write(&App_Object, b"poisoned").expect("corrupt object");

	Clear_Built(&Second);

	let Second_Full = AtomicUsize::new(0);

	let Second_Materialize = AtomicUsize::new(0);

	assert_eq!(
		Ok(()),

		Run_Stage(
			&Second_Context,

			&Second,

			&Env,

			&Second_Full,

			&Second_Materialize
		)
	);

	assert_eq!(1, Second_Full.load(Ordering::SeqCst));

	assert_eq!(0, Second_Materialize.load(Ordering::SeqCst));

	let Healed = Read(&Shared, &Fingerprint).expect("healed marker");

	assert_eq!(Seen.Sky, Healed.Sky);

	assert!(App_Object.is_file());

	let Index = Seen
		.Sky_Files
		.iter()
		.find(|Each| Each.At == "index.html")
		.expect("index row")
		.clone();

	std::fs::remove_file(Shared.join("objects").join(&Index.Digest))
		.expect("remove object");

	Clear_Built(&Second);

	assert_eq!(
		Ok(()),

		Run_Stage(
			&Second_Context,

			&Second,

			&Env,

			&Second_Full,

			&Second_Materialize
		)
	);

	assert_eq!(2, Second_Full.load(Ordering::SeqCst));

	assert_eq!(0, Second_Materialize.load(Ordering::SeqCst));
}

/// A tampered Sky digest is rejected by `Read`; tampered rows that are
/// internally consistent still fail restore when the named object is absent.
#[test]
fn Stage_Rejects_Tampered_Sky_Digest_And_Rows() {

	let First = Temp::New("tamper-first");

	let Second = Temp::New("tamper-second");

	let Env = First.Env();

	let Shared = First.Path("SharedCache");

	let First_Context = Context_At(&Shared, &First.Root);

	let Second_Context = Context_At(&Shared, &Second.Root);

	let Grace = Duration::from_secs(300);

	assert_eq!(
		Ok(()),

		Run_Stage(
			&First_Context,

			&First,

			&Env,

			&AtomicUsize::new(0),

			&AtomicUsize::new(0)
		)
	);

	let Fingerprint =
		Fingerprint::Fn(&First.Root, &Env, None).expect("fingerprint");

	let Seen = Read(&Shared, &Fingerprint).expect("marker");

	let Mutated = Record { Sky:"0".repeat(64), ..Seen };

	assert!(Write(&Shared, &Mutated, Grace).0);

	assert_eq!(None, Read(&Shared, &Fingerprint));

	Clear_Built(&Second);

	let Second_Full = AtomicUsize::new(0);

	let Second_Materialize = AtomicUsize::new(0);

	assert_eq!(
		Ok(()),

		Run_Stage(
			&Second_Context,

			&Second,

			&Env,

			&Second_Full,

			&Second_Materialize
		)
	);

	assert_eq!(1, Second_Full.load(Ordering::SeqCst));

	assert_eq!(0, Second_Materialize.load(Ordering::SeqCst));

	let Valid = Read(&Shared, &Fingerprint).expect("marker after full");

	let mut Tampered = Valid.Sky_Files.clone();

	Tampered.first_mut().expect("row").Digest = "f".repeat(64);

	let Mutated = Record {
		Sky:Sky_Digest::From_Rows(&Tampered),

		Sky_Files:Tampered,

		..Valid
	};

	assert!(Write(&Shared, &Mutated, Grace).0);

	assert!(Read(&Shared, &Fingerprint).is_some());

	Clear_Built(&Second);

	assert_eq!(
		Ok(()),

		Run_Stage(
			&Second_Context,

			&Second,

			&Env,

			&Second_Full,

			&Second_Materialize
		)
	);

	assert_eq!(2, Second_Full.load(Ordering::SeqCst));

	assert_eq!(0, Second_Materialize.load(Ordering::SeqCst));
}

/// Stale extra files below the Sky pages root are removed before the restored
/// tree digest is verified and the repair path runs.
#[test]
fn Stage_Removes_Stale_Sky_Extra_Files_Before_Repair() {

	let First = Temp::New("stale-first");

	let Second = Temp::New("stale-second");

	let Env = First.Env();

	let Shared = First.Path("SharedCache");

	let First_Context = Context_At(&Shared, &First.Root);

	let Second_Context = Context_At(&Shared, &Second.Root);

	assert_eq!(
		Ok(()),

		Run_Stage(
			&First_Context,

			&First,

			&Env,

			&AtomicUsize::new(0),

			&AtomicUsize::new(0)
		)
	);

	let Fingerprint =
		Fingerprint::Fn(&First.Root, &Env, None).expect("fingerprint");

	let Seen = Read(&Shared, &Fingerprint).expect("marker");

	Clear_Built(&Second);

	Second.Write("Element/Sky/Target/stale/old.html", "old\n");

	Second.Write("Element/Sky/Target/leftover.js", "old\n");

	let Second_Full = AtomicUsize::new(0);

	let Second_Materialize = AtomicUsize::new(0);

	assert_eq!(
		Ok(()),

		Run_Stage(
			&Second_Context,

			&Second,

			&Env,

			&Second_Full,

			&Second_Materialize
		)
	);

	assert_eq!(0, Second_Full.load(Ordering::SeqCst));

	assert_eq!(1, Second_Materialize.load(Ordering::SeqCst));

	assert!(!Second.Path("Element/Sky/Target/stale/old.html").exists());

	assert!(!Second.Path("Element/Sky/Target/leftover.js").exists());

	assert_eq!(
		Some(Seen.Sky),

		Sky_Digest::Fn(&Second.Path("Element/Sky/Target"))
	);
}

/// An evicted frontend record is a miss and runs Full again.
#[test]
fn Stage_Runs_Full_When_Frontend_Record_Is_Evicted() {

	let First = Temp::New("evict-first");

	let Second = Temp::New("evict-second");

	let Env = First.Env();

	let Shared = First.Path("SharedCache");

	let First_Context = Context_At(&Shared, &First.Root);

	let Second_Context = Context_At(&Shared, &Second.Root);

	assert_eq!(
		Ok(()),

		Run_Stage(
			&First_Context,

			&First,

			&Env,

			&AtomicUsize::new(0),

			&AtomicUsize::new(0)
		)
	);

	let Fingerprint =
		Fingerprint::Fn(&First.Root, &Env, None).expect("fingerprint");

	let Key = Key_Of(&Fingerprint).expect("key");

	let Manager = Manager_Of(&Shared, Duration::from_secs(300));

	assert_eq!(Hosted::Cache::Manager::Evict::Removed, Manager.Evict(&Key));

	assert_eq!(None, Read(&Shared, &Fingerprint));

	Clear_Built(&Second);

	let Second_Full = AtomicUsize::new(0);

	let Second_Materialize = AtomicUsize::new(0);

	assert_eq!(
		Ok(()),

		Run_Stage(
			&Second_Context,

			&Second,

			&Env,

			&Second_Full,

			&Second_Materialize
		)
	);

	assert_eq!(1, Second_Full.load(Ordering::SeqCst));

	assert_eq!(0, Second_Materialize.load(Ordering::SeqCst));
}

/// Collection keeps referenced and leased Sky objects and removes only old
/// unreferenced canonical objects; non-canonical names stay untouched.
#[test]
fn Marker_Collect_Sweeps_Orphan_Sky_Objects_And_Keeps_Leased() {

	let Temp = Temp::New("collect");

	let Dir = Temp.Path("cache");

	let Grace = Duration::from_secs(300);

	let Fingerprint = "a".repeat(64);

	let Referenced_Bytes = b"<html>v1</html>\n";

	let Row = Sky_Row("index.html", Referenced_Bytes);

	let Marker = Marker_Of(&Fingerprint, vec![Row.clone()], "-");

	let Manager = Manager_Of(&Dir, Grace);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,

		&Row.Digest,

		Referenced_Bytes
	));

	let Orphan_Bytes = b"orphan";

	let Orphan_Digest = Hosted::Digest::Bytes::Fn(Orphan_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,

		&Orphan_Digest,

		Orphan_Bytes
	));

	let Young_Bytes = b"young";

	let Young_Digest = Hosted::Digest::Bytes::Fn(Young_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,

		&Young_Digest,

		Young_Bytes
	));

	let Objects = Dir.join("objects");

	let Old = std::time::SystemTime::now() - Duration::from_secs(600);

	std::fs::OpenOptions::new()
		.write(true)
		.open(Objects.join(&Orphan_Digest))
		.expect("open orphan")
		.set_modified(Old)
		.expect("age orphan");

	let Non_Canonical = Objects.join("other");

	std::fs::write(&Non_Canonical, b"other").expect("write non-canonical");

	assert!(Write(&Dir, &Marker, Grace).0);

	let Held = Lease(&Dir, &Fingerprint, Grace).expect("lease");

	let Removed = Collect(&Dir, &Fingerprint, Grace);

	assert_eq!(1, Removed);

	assert!(Objects.join(&Row.Digest).is_file());

	assert!(Objects.join(&Young_Digest).is_file());

	assert!(!Objects.join(&Orphan_Digest).exists());

	assert!(Non_Canonical.is_file());

	assert_eq!(Some(Marker.clone()), Read(&Dir, &Fingerprint));

	drop(Held);

	let Key = Key_Of(&Fingerprint).expect("key");

	assert_eq!(Hosted::Cache::Manager::Evict::Removed, Manager.Evict(&Key));

	std::fs::OpenOptions::new()
		.write(true)
		.open(Objects.join(&Row.Digest))
		.expect("open referenced")
		.set_modified(Old)
		.expect("age referenced");

	let Removed = Collect(&Dir, &Fingerprint, Grace);

	assert_eq!(1, Removed);

	assert!(!Objects.join(&Row.Digest).exists());
}

/// `Run` with the reactor build flag unset calls the full stage directly.
#[test]
fn Disabled_Run_Calls_Full_Without_Cache() {

	if !matches!(
		Hosted::Environment::Read::String("LAND_REACTOR_BUILD")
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
