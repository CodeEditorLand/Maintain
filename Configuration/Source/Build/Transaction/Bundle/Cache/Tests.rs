// Build::Transaction::Bundle::Cache::Tests: focused pure checks for the bundle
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
		self,
		File_Row,
		Key_Of,
		Manager_Of,
		Marker as Record,
		Read,
		TEMP_PREFIX,
		Write,
	},
	Outputs,
	Run::{
		self,
		Context,
		Counters,
		Fn_With,
	},
};

use crate::Build::Transaction::Bundle::Contract::Request::ContractRequestRow as Request;

/// Relative output directory of the synthetic bundle.
const OUT_REL:&str = "Element/Rest/Target/Bundle/demo-0123456789ab/electron";

/// A unique scratch workspace removed on drop.
struct Temp {

	Root:PathBuf,
}

impl Temp {

	/// Create a fresh scratch workspace with the minimal bundle inputs.
	fn New(Name:&str) -> Self {
		static NEXT:AtomicUsize = AtomicUsize::new(0);

		let Root = std::env::temp_dir().join(format!(
			"land-bundle-cache-test-{}-{}-{Name}",

			std::process::id(),

			NEXT.fetch_add(1, Ordering::Relaxed)
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch root");

		let This = Self { Root };

		This.Write("Cargo.toml", "[workspace]\n");

		This.Write("Rest.exe", "rest-v1\n");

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
}

impl Drop for Temp {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// The stable request of a cacheable bundled build.
fn Sample_Request() -> Request {

	Request {
		Schema:"land.rest.bundle.request.v1".to_string(),

		Build_ID:"demo-0123456789ab".to_string(),

		Profile:"Demo".to_string(),

		Route:"Demo".to_string(),

		Variant:"electron".to_string(),

		Mode:"bundled".to_string(),

		Entry:"workbench".to_string(),

		Out_Directory:"Element/Rest/Target/Bundle".to_string(),

		Base_URL:"/RestBundle/electron/".to_string(),

		Shims:Vec::new(),

		Overlays:Vec::new(),

		Defines:BBTreeMap::new(),

		Externals:Vec::new(),

		Source_Digest:"a".repeat(64),

		Cache_Key:"b".repeat(64),
	}
}

/// The stable environment of a cacheable run.
fn Sample_Env() -> BBTreeMap<String, String> {

	let mut Env = BBTreeMap::new();

	Env.insert("NODE_ENV".to_string(), "production".to_string());

	Env
}

/// Write a synthetic Rest bundle: two chunks plus a manifest listing them,
/// returning the manifest digest.
fn Write_Bundle(Out_Directory:&Path, Tag:&str) -> String {

	std::fs::create_dir_all(Out_Directory.join("chunks")).expect("bundle dirs");

	let App = format!("console.log(\"{Tag}\");\n");

	let Other = format!("export const Other = \"{Tag}\";\n");

	std::fs::write(Out_Directory.join("chunks/app.js"), &App).expect("app");

	std::fs::write(Out_Directory.join("chunks/other.js"), &Other)
		.expect("other");

	let App_Digest = Hosted::Digest::Bytes::Fn(App.as_bytes());

	let Other_Digest = Hosted::Digest::Bytes::Fn(Other.as_bytes());

	let Manifest = format!(
		"{{\"schema\":\"land.rest.bundle.manifest.v1\",\"files\":[{{\"path\":\
		 \"chunks/app.js\",\"sha256\":\"{App_Digest}\"}},{{\"path\":\
		 \"chunks/other.js\",\"sha256\":\"{Other_Digest}\"}}],\"entry\":\
		 \"chunks/app.js\"}}\n"
	);

	std::fs::write(Out_Directory.join("manifest.json"), &Manifest)
		.expect("manifest");

	Hosted::Digest::Bytes::Fn(Manifest.as_bytes())
}

/// A synthetic validator: the manifest exists, every listed file matches its
/// recorded SHA-256, and the manifest text digest is returned.
fn Check_Outputs(Out_Directory:&Path) -> Result<String, String> {

	let Text = std::fs::read_to_string(Out_Directory.join("manifest.json"))
		.map_err(|Each| format!("manifest: {Each}"))?;

	let Rows = Outputs::Manifest_Files(&Text)
		.ok_or_else(|| String::from("manifest files"))?;

	for (Path, Digest) in Rows {
		if Hosted::Digest::Bytes::Fn(
			&std::fs::read(Out_Directory.join(&Path))
				.map_err(|Each| format!("file {Path}: {Each}"))?,
		) != Digest
		{
			return Err(format!("file {Path}: digest mismatch"));
		}
	}

	Ok(Hosted::Digest::Bytes::Fn(Text.as_bytes()))
}

/// A cache context rooted at a scratch cache directory.
fn Test_Context(Temp:&Temp) -> Context {

	Context {
		Dir:Temp.Path("cache"),

		Workspace:Temp.Root.clone(),

		Temp_Grace:Duration::from_secs(300),

		Max_Records:8,

		Counters:Arc::new(Counters::default()),
	}
}

/// The fingerprint is stable across runs and changes with the request and the
/// bundle-shaping environment; rebuilding the generator binary does not move
/// the semantic identity.
#[test]
fn Fingerprint_Stable_And_Tracks_Request_Env_And_Generator() {

	let Temp = Temp::New("fingerprint");

	let Env = Sample_Env();

	let Generator = Temp.Path("Rest.exe");

	let Request = Sample_Request();

	let First = Fingerprint::Fn(&Request, OUT_REL, Some(&Generator), &Env)
		.expect("fingerprint");

	assert_eq!(First.len(), 64);

	assert_eq!(
		Some(First.clone()),

		Fingerprint::Fn(&Request, OUT_REL, Some(&Generator), &Env),

		"same inputs, same fingerprint"
	);

	let mut Changed_Request = Sample_Request();

	Changed_Request.Defines.insert("Dev".to_string(), "true".to_string());

	assert_ne!(
		First,

		Fingerprint::Fn(&Changed_Request, OUT_REL, Some(&Generator), &Env)
			.expect("fingerprint"),

		"request defines"
	);

	let mut Changed_Env = Env.clone();

	Changed_Env.insert("Product".to_string(), "Other".to_string());

	assert_ne!(
		First,

		Fingerprint::Fn(&Request, OUT_REL, Some(&Generator), &Changed_Env)
			.expect("fingerprint"),

		"environment"
	);

	assert_ne!(
		First,

		Fingerprint::Fn(
			&Request,

			"Element/Rest/Target/Bundle/other",

			Some(&Generator),

			&Env
		)
		.expect("fingerprint"),

		"output location"
	);

	// Rebuilding the Rest binary with unchanged bundler semantics keeps the
	// semantic identity stable; the key carries `Fingerprint::GENERATOR`.
	Temp.Write("Rest.exe", "rest-v2-longer\n");

	assert_eq!(
		First,

		Fingerprint::Fn(&Request, OUT_REL, Some(&Generator), &Env)
			.expect("fingerprint"),

		"a generator binary rebuild must not invalidate the bundle cache"
	);

	assert_eq!(None, Fingerprint::Fn(&Request, OUT_REL, None, &Env));

	assert_eq!(
		None,

		Fingerprint::Fn(
			&Request,

			OUT_REL,

			Some(Temp.Path("missing/Rest.exe").as_path()),

			&Env
		)
	);
}

/// The explicit test-build identity changes the bundle cache key, and the
/// default roots are stable when blank or named explicitly.
#[cfg(feature = "TestStage")]
#[test]
fn Fingerprint_Tracks_Test_Build_Identity() {

	let Temp = Temp::New("test-axis");

	let Generator = Temp.Path("Rest.exe");

	let Request = Sample_Request();

	let mut Product = Sample_Env();

	Product.insert("LandTestMode".to_string(), "0".to_string());

	let Base = Fingerprint::Fn(&Request, OUT_REL, Some(&Generator), &Product)
		.expect("product fingerprint");

	let mut Test = Product.clone();

	Test.insert("LandTestMode".to_string(), "1".to_string());

	Test.insert("LandTestRoots".to_string(), String::new());

	Test.insert("LandTestHarness".to_string(), String::new());

	let Enabled = Fingerprint::Fn(&Request, OUT_REL, Some(&Generator), &Test)
		.expect("test fingerprint");

	assert_ne!(Base, Enabled, "test mode must invalidate the bundle");

	let mut Other_Roots = Test.clone();

	Other_Roots.insert(
		"LandTestRoots".to_string(),

		"vs/editor/test/common".to_string(),
	);

	assert_ne!(
		Enabled,

		Fingerprint::Fn(&Request, OUT_REL, Some(&Generator), &Other_Roots)
			.expect("other roots")
	);

	let mut Other_Harness = Test.clone();

	Other_Harness
		.insert("LandTestHarness".to_string(), "Custom/Harness".to_string());

	assert_ne!(
		Enabled,

		Fingerprint::Fn(&Request, OUT_REL, Some(&Generator), &Other_Harness)
			.expect("other harness")
	);

	let mut Default_Roots = Test.clone();

	Default_Roots
		.insert("LandTestRoots".to_string(), "vs/base/test/common".to_string());

	assert_eq!(
		Enabled,

		Fingerprint::Fn(&Request, OUT_REL, Some(&Generator), &Default_Roots)
			.expect("default roots")
	);
}

/// The record round-trips through the shared manager and rejects stale,
/// corrupt, unsafe, duplicate or incomplete payloads.
#[test]
fn Marker_Round_Trips_And_Rejects_Malformed() {

	let Marker = Record {
		Fingerprint:"a".repeat(64),

		Manifest:"b".repeat(64),

		Files:vec![
			File_Row {
				Path:"chunks/app.js".to_string(),

				Size:12,

				Digest:"c".repeat(64),
			},

			File_Row {
				Path:"chunks/a\tb\\c.js".to_string(),

				Size:1,

				Digest:"d".repeat(64),
			},
		],
	};

	let Temp = Temp::New("marker-round-trip");

	let Dir = Temp.Path("cache");

	let Grace = Duration::from_secs(300);

	let (Recorded, Pruned) = Write(&Dir, &Marker, Grace);

	assert!(Recorded);

	assert_eq!(0, Pruned);

	assert_eq!(Some(Marker.clone()), Read(&Dir, &Marker.Fingerprint));

	// Another fingerprint is a different slot: a miss, never a false hit.
	assert_eq!(None, Read(&Dir, &"e".repeat(64)));

	let Key = Key_Of(&Marker.Fingerprint).expect("valid key");

	let Manager = Manager_Of(&Dir, Grace, 0);

	// Wrongly typed payload is corrupt: a miss.
	Manager
		.Write(&Key, &serde_json::json!({"Fingerprint":7}))
		.expect("write wrong type");

	assert_eq!(None, Read(&Dir, &Marker.Fingerprint));

	// Invalid records written through the manager are rejected on read.
	let Bad = [
		Record {
			Fingerprint:"a".repeat(64),

			Manifest:"b".repeat(64),

			Files:vec![File_Row {
				Path:"../escape.js".to_string(),

				Size:1,

				Digest:"c".repeat(64),
			}],
		},

		Record {
			Fingerprint:"a".repeat(64),

			Manifest:"b".repeat(64),

			Files:vec![
				File_Row {
					Path:"a.js".to_string(),

					Size:1,

					Digest:"c".repeat(64),
				},

				File_Row {
					Path:"a.js".to_string(),

					Size:2,

					Digest:"d".repeat(64),
				},
			],
		},

		Record {
			Fingerprint:"a".repeat(64),

			Manifest:"b".repeat(64),

			Files:Vec::new(),
		},

		Record {
			Fingerprint:"a".repeat(64),

			Manifest:"not-hex".to_string(),

			Files:vec![File_Row {
				Path:"a.js".to_string(),

				Size:1,

				Digest:"c".repeat(64),
			}],
		},
	];

	for Each in &Bad {
		Manager.Write(&Key, Each).expect("write invalid record");

		assert_eq!(None, Read(&Dir, &Marker.Fingerprint));
	}
}

/// Manifest file rows reject unsafe paths, malformed digests, duplicates and
/// an empty list.
#[test]
fn Manifest_Files_Rejects_Unsafe_And_Malformed() {

	let Digest = "a".repeat(64);

	let Good = format!(
		"{{\"files\":[{{\"path\":\"chunks/app.js\",\"sha256\":\"{}\"}}]}}",

		"A".repeat(64)
	);

	let Rows = Outputs::Manifest_Files(&Good).expect("rows");

	assert_eq!(1, Rows.len());

	assert_eq!("chunks/app.js", Rows[0].0.as_str());

	assert_eq!(Digest, Rows[0].1);

	assert_eq!(None, Outputs::Manifest_Files("not json"));

	assert_eq!(None, Outputs::Manifest_Files("{\"files\":[]}"));

	assert_eq!(
		None,

		Outputs::Manifest_Files(&format!(
			"{{\"files\":[{{\"path\":\"../a.js\",\"sha256\":\"{Digest}\"}}]}}"
		))
	);

	assert_eq!(
		None,

		Outputs::Manifest_Files(
			"{\"files\":[{\"path\":\"a.js\",\"sha256\":\"abc\"}]}"
		)
	);

	assert_eq!(
		None,

		Outputs::Manifest_Files(&format!(
			"{{\"files\":[{{\"path\":\"a.js\",\"sha256\":\"{Digest}\"}},\
		 {{\"path\":\"a.js\",\"sha256\":\"{Digest}\"}}]}}"
		))
	);
}

/// The stage runs on a miss, skips on a hit, repairs missing or altered
/// outputs from verified blobs, and runs again when an input changes.
#[test]
fn Stage_Skips_Then_Repairs_Then_Rebuilds() {

	let Temp = Temp::New("stage");

	let Context = Test_Context(&Temp);

	let Request = Sample_Request();

	let Out_Directory = Temp.Path(OUT_REL);

	let Env = Sample_Env();

	let Generator = Temp.Path("Rest.exe");

	let Full = AtomicUsize::new(0);

	let Run = |Req:&Request,

	           Gen:Option<&Path>,

	           Env_Arg:&BBTreeMap<String, String>| {
		Fn_With(
			&Context,

			Req,

			&Out_Directory,

			OUT_REL,

			Gen,

			Env_Arg,

			|| {
				Full.fetch_add(1, Ordering::SeqCst);

				Ok::<String, String>(Write_Bundle(&Out_Directory, "v1"))
			},

			|| Check_Outputs(&Out_Directory),
		)
	};

	assert!(
		Run(&Request, Some(&Generator), &Env).is_ok(),

		"first run misses and records"
	);

	assert_eq!(1, Full.load(Ordering::SeqCst));

	let First = Check_Outputs(&Out_Directory).expect("outputs");

	assert_eq!(
		Ok(First.clone()),

		Run(&Request, Some(&Generator), &Env),

		"second run hits"
	);

	assert_eq!(1, Full.load(Ordering::SeqCst));

	let Before = Context.Counters.Snapshot();

	assert_eq!(1, Before.Hits);

	assert_eq!(1, Before.Misses);

	std::fs::remove_file(Out_Directory.join("chunks/app.js"))
		.expect("remove app");

	assert_eq!(
		Ok(First.clone()),

		Run(&Request, Some(&Generator), &Env),

		"third run repairs a lost output"
	);

	assert_eq!(1, Full.load(Ordering::SeqCst));

	assert_eq!(
		"console.log(\"v1\");\n".to_string(),

		std::fs::read_to_string(Out_Directory.join("chunks/app.js"))
			.expect("restored app")
	);

	std::fs::write(Out_Directory.join("chunks/other.js"), "tampered\n")
		.expect("tamper");

	assert_eq!(
		Ok(First.clone()),

		Run(&Request, Some(&Generator), &Env),

		"fourth run repairs an altered output"
	);

	assert_eq!(1, Full.load(Ordering::SeqCst));

	assert_eq!(2, Context.Counters.Snapshot().Repairs);

	std::fs::remove_file(Out_Directory.join("manifest.json"))
		.expect("remove manifest");

	assert_eq!(
		Ok(First.clone()),

		Run(&Request, Some(&Generator), &Env),

		"fifth run repairs the manifest"
	);

	assert_eq!(1, Full.load(Ordering::SeqCst));

	let After_Repair = Context.Counters.Snapshot();

	assert_eq!(3, After_Repair.Repairs);

	assert_eq!(1, After_Repair.Hits);

	// A rebuilt generator binary with unchanged bundler semantics keeps the
	// semantic fingerprint and stays a hit; the key carries `GENERATOR`.
	Temp.Write("Rest.exe", "rest-v2-longer\n");

	assert_eq!(
		Ok(First.clone()),

		Run(&Request, Some(&Generator), &Env),

		"sixth run hits on a rebuilt generator with unchanged semantics"
	);

	assert_eq!(1, Full.load(Ordering::SeqCst));

	assert_eq!(1, Context.Counters.Snapshot().Misses);

	let mut Changed = Sample_Request();

	Changed.Defines.insert("Dev".to_string(), "true".to_string());

	assert_eq!(
		Ok(First.clone()),

		Run(&Changed, Some(&Generator), &Env),

		"seventh run misses on a changed request"
	);

	assert_eq!(2, Full.load(Ordering::SeqCst));

	assert_eq!(2, Context.Counters.Snapshot().Misses);

	assert_eq!(
		Ok(First.clone()),

		Run(&Request, None, &Env),

		"eighth run skips the cache without a generator"
	);

	assert_eq!(3, Full.load(Ordering::SeqCst));

	assert_eq!(1, Context.Counters.Snapshot().Skips);
}

/// A failed stage returns its error unchanged and records no marker; a failed
/// repair falls back to the full stage and keeps the old marker.
#[test]
fn Stage_Propagates_Errors_Without_Recording_Failures() {

	let Temp = Temp::New("errors");

	let Context = Test_Context(&Temp);

	let Request = Sample_Request();

	let Out_Directory = Temp.Path(OUT_REL);

	let Env = Sample_Env();

	let Generator = Temp.Path("Rest.exe");

	assert_eq!(
		Err("rest failed".to_string()),

		Fn_With::<String>(
			&Context,

			&Request,

			&Out_Directory,

			OUT_REL,

			Some(&Generator),

			&Env,

			|| Err("rest failed".to_string()),

			|| Check_Outputs(&Out_Directory),
		)
	);

	let Fingerprint =
		Fingerprint::Fn(&Request, OUT_REL, Some(&Generator), &Env)
			.expect("fingerprint");

	assert!(Marker::Read(&Context.Dir, &Fingerprint).is_none());

	assert!(
		Fn_With::<String>(
			&Context,

			&Request,

			&Out_Directory,

			OUT_REL,

			Some(&Generator),

			&Env,

			|| Ok(Write_Bundle(&Out_Directory, "v1")),

			|| Check_Outputs(&Out_Directory),
		)
		.is_ok()
	);

	let Seen =
		Marker::Read(&Context.Dir, &Fingerprint).expect("recorded marker");

	let App = Seen
		.Files
		.iter()
		.find(|Each| Each.Path == "chunks/app.js")
		.expect("app row");

	std::fs::remove_file(Out_Directory.join("chunks/app.js"))
		.expect("remove app");

	std::fs::remove_file(Context.Dir.join("objects").join(&App.Digest))
		.expect("remove blob");

	let Full = AtomicUsize::new(0);

	assert_eq!(
		Err("rest failed again".to_string()),

		Fn_With::<String>(
			&Context,

			&Request,

			&Out_Directory,

			OUT_REL,

			Some(&Generator),

			&Env,

			|| {
				Full.fetch_add(1, Ordering::SeqCst);

				Err("rest failed again".to_string())
			},

			|| Check_Outputs(&Out_Directory),
		)
	);

	assert_eq!(
		1,

		Full.load(Ordering::SeqCst),

		"a missing blob falls back to the full stage"
	);

	assert!(
		Marker::Read(&Context.Dir, &Fingerprint).is_some(),

		"the old marker is kept for a later repair or rebuild"
	);

	assert!(
		Fn_With::<String>(
			&Context,

			&Request,

			&Out_Directory,

			OUT_REL,

			Some(&Generator),

			&Env,

			|| {
				Full.fetch_add(1, Ordering::SeqCst);

				Ok(Write_Bundle(&Out_Directory, "v1"))
			},

			|| Check_Outputs(&Out_Directory),
		)
		.is_ok()
	);

	assert_eq!(2, Full.load(Ordering::SeqCst));
}

/// Marker writes prune only this cache's own temp files older than the grace
/// period; unknown files and young temp files are left alone.
#[test]
fn Marker_Write_Prunes_Only_Stale_Temps() {

	let Temp = Temp::New("hygiene");

	let Dir = Temp.Path("cache");

	let Blobs = Dir.join("objects");

	std::fs::create_dir_all(&Blobs).expect("cache dirs");

	let Stale = Dir.join(format!("{TEMP_PREFIX}stale"));

	let Stale_Blob = Blobs.join(format!("{TEMP_PREFIX}stale-blob"));

	let Young = Dir.join(format!("{TEMP_PREFIX}young"));

	let Unknown = Dir.join("other.tmp");

	std::fs::write(&Stale, "stale").expect("stale temp");

	std::fs::write(&Stale_Blob, "stale blob").expect("stale blob temp");

	std::fs::write(&Young, "young").expect("young temp");

	std::fs::write(&Unknown, "other").expect("unknown file");

	let Old_Time = std::time::SystemTime::now() - Duration::from_secs(600);

	for At in [&Stale, &Stale_Blob] {
		std::fs::OpenOptions::new()
			.write(true)
			.open(At)
			.expect("open temp")
			.set_modified(Old_Time)
			.expect("age temp");
	}

	let Marker = Record {
		Fingerprint:"a".repeat(64),

		Manifest:"b".repeat(64),

		Files:vec![File_Row {
			Path:"chunks/app.js".to_string(),

			Size:1,

			Digest:"c".repeat(64),
		}],
	};

	let (Recorded, Pruned) = Write(&Dir, &Marker, Duration::from_secs(300));

	assert!(Recorded);

	assert_eq!(2, Pruned);

	assert!(!Stale.exists());

	assert!(!Stale_Blob.exists());

	assert!(Young.exists());

	assert!(Unknown.exists());

	assert_eq!(Some(Marker), Read(&Dir, &"a".repeat(64)));
}

/// Collection keeps the current and newest records up to the cap, deletes
/// orphan blobs only once they are older than the grace period, and leaves
/// referenced blobs alone.
#[test]
fn Collect_Evicts_Old_Records_And_Orphan_Blobs() {

	let Temp = Temp::New("collect");

	let Dir = Temp.Path("cache");

	let Blobs = Dir.join("objects");

	std::fs::create_dir_all(&Blobs).expect("cache dirs");

	let Keys = ["1".repeat(64), "2".repeat(64), "3".repeat(64)];

	let Digests = ["a".repeat(64), "b".repeat(64), "c".repeat(64)];

	let Manifest = "f".repeat(64);

	for (Index, Key) in Keys.iter().enumerate() {
		let Marker = Record {
			Fingerprint:Key.clone(),

			Manifest:Manifest.clone(),

			Files:vec![File_Row {
				Path:"chunks/app.js".to_string(),

				Size:1,

				Digest:Digests[Index].clone(),
			}],
		};

		let (Recorded, _) = Write(&Dir, &Marker, Duration::from_secs(300));

		assert!(Recorded);

		std::thread::sleep(Duration::from_millis(5));
	}

	std::fs::write(Blobs.join(&Manifest), "manifest").expect("manifest blob");

	for Digest in &Digests {
		std::fs::write(Blobs.join(Digest), "blob").expect("blob");
	}

	let Orphan = "d".repeat(64);

	let Young_Orphan = "e".repeat(64);

	std::fs::write(Blobs.join(&Orphan), "orphan").expect("orphan");

	std::fs::write(Blobs.join(&Young_Orphan), "young orphan")
		.expect("young orphan");

	let Old_Time = std::time::SystemTime::now() - Duration::from_secs(600);

	let Orphan_At = Blobs.join(&Orphan);

	let First_Blob_At = Blobs.join(&Digests[0]);

	for At in [&Orphan_At, &First_Blob_At] {
		std::fs::OpenOptions::new()
			.write(true)
			.open(At)
			.expect("open")
			.set_modified(Old_Time)
			.expect("age");
	}

	assert_eq!(3, Marker::Collect(&Dir, &Keys[2], 2, Duration::from_secs(300)));

	assert!(Read(&Dir, &Keys[0]).is_none());

	assert!(Read(&Dir, &Keys[1]).is_some());

	assert!(Read(&Dir, &Keys[2]).is_some());

	assert!(!Blobs.join(&Digests[0]).exists());

	assert!(Blobs.join(&Digests[1]).exists());

	assert!(Blobs.join(&Digests[2]).exists());

	assert!(Blobs.join(&Manifest).exists());

	assert!(!Blobs.join(&Orphan).exists());

	assert!(Blobs.join(&Young_Orphan).exists());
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

	let Request = Sample_Request();

	let Out_Directory = Temp.Path(OUT_REL);

	let Env = Sample_Env();

	let Generator = Temp.Path("Rest.exe");

	let Full = AtomicUsize::new(0);

	assert!(
		Run::Fn(
			&Temp.Root,

			&Request,

			&Out_Directory,

			OUT_REL,

			Some(&Generator),

			&Env,

			|| {
				Full.fetch_add(1, Ordering::SeqCst);

				Ok::<String, String>(Write_Bundle(&Out_Directory, "v1"))
			},

			|| Check_Outputs(&Out_Directory),
		)
		.is_ok()
	);

	assert_eq!(1, Full.load(Ordering::SeqCst));

	assert!(!Temp.Path("Target/build-reactor/bundle-cache").exists());
}

/// Capture and restore stream large bundle outputs and a large manifest
/// through the content-addressed objects.
#[test]
fn Capture_And_Restore_Stream_Large_Bundle_Outputs() {

	let Temp = Temp::New("large-capture");

	let Dir = Temp.Path("cache");

	let Out_Directory = Temp.Path("bundle-out");

	std::fs::create_dir_all(Out_Directory.join("chunks")).expect("out dir");

	let Large:Vec<u8> = (0..200_000usize)
		.map(|Index| ((Index * 31) % 251) as u8)
		.collect();

	std::fs::write(Out_Directory.join("chunks/app.js"), &Large)
		.expect("large output");

	let App_Digest = Hosted::Digest::Bytes::Fn(&Large);

	let Padding = "x".repeat(200_000);

	let Manifest = format!(
		"{{\"schema\":\"land.rest.bundle.manifest.v1\",\"pad\":\"{Padding}\",\"files\":[{{\"path\":\"chunks/app.js\",\"sha256\":\"{App_Digest}\"}}],\"entry\":\"chunks/app.js\"}}\n"
	);

	std::fs::write(Out_Directory.join("manifest.json"), &Manifest)
		.expect("manifest");

	let Manifest_Digest = Hosted::Digest::Bytes::Fn(Manifest.as_bytes());

	let Seen = Outputs::Capture(&Dir, &Out_Directory, "fp", &Manifest_Digest)
		.expect("capture large output");

	assert_eq!(1, Seen.Files.len());

	assert_eq!(Large.len() as u64, Seen.Files[0].Size);

	assert_eq!(App_Digest, Seen.Files[0].Digest);

	assert!(Hosted::Cache::Object::Matches(&Dir, &App_Digest));

	assert!(Hosted::Cache::Object::Matches(&Dir, &Manifest_Digest));

	std::fs::remove_file(Out_Directory.join("chunks/app.js"))
		.expect("remove output");

	assert_eq!(Some(1), Outputs::Restore(&Dir, &Out_Directory, &Seen));

	assert_eq!(
		Large,

		std::fs::read(Out_Directory.join("chunks/app.js")).expect("restored")
	);
}
