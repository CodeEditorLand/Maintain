use std::{
	path::PathBuf,
	sync::atomic::{AtomicU64, AtomicUsize, Ordering},
	time::Duration,
};

use super::*;

/// A unique scratch directory removed on drop.
struct Temp {

	Root:PathBuf,
}

impl Temp {

	/// Create an empty scratch directory for one test.
	fn New(Name:&str) -> Self {
		static NEXT:AtomicU64 = AtomicU64::new(0);

		let Root = std::env::temp_dir().join(format!(
			"land-model-cache-test-{}-{}-{Name}",

			std::process::id(),

			NEXT.fetch_add(1, Ordering::Relaxed)
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch root");

		Self { Root }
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

	/// Create a minimal workspace whose source fingerprint is non-empty.
	fn Workspace(&self) -> PathBuf {
		let Workspace = self.Path("ws");

		self.Write("ws/Cargo.toml", "[workspace]\n");

		self.Write("ws/Cargo.lock", "version = 4\n");

		self.Write(
			"ws/Element/Maintain/Cargo.toml",

			"[package]\nname = \"Maintain\"\n",
		);

		self.Write(
			"ws/Substrate/Constructive/Source/Render.rs",

			"pub fn Render() -> &'static str { \"v1\" }\n",
		);

		self.Write(
			"ws/Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Model/Cache.rs",

			"// model cache\n",
		);

		Workspace
	}
}

impl Drop for Temp {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// A complete fixture: cache context, store file and output directories.
fn Fixture(Temp:&Temp) -> (Reactor::Context, PathBuf) {

	let Workspace = Temp.Workspace();

	let Generated = Temp.Path("generated");

	let Out = Temp.Path("out");

	std::fs::create_dir_all(&Generated).expect("generated");

	std::fs::create_dir_all(Out.join("Expanded")).expect("expanded");

	let Knowledge = Temp.Write("Knowledge.redb", "store-v1");

	(
		Reactor::Context {
			Dir:Temp.Path("cache"),

			Workspace,

			Generated,

			Expanded:Out.join("Expanded"),

			Limits:Reactor::Limits {
				Lock_Wait:Duration::from_millis(200),

				..Reactor::Limits::default()
			},
		},

		Knowledge,
	)
}

/// The single output slot used by the synthetic model stage.
fn Slots() -> Vec<Slot> { vec![(Place::Generated, "Model.rs")] }

/// A synthetic model emitter that writes one file and adds two directives.
fn Execute<'a>(
	Calls:&'a AtomicUsize,

	Generated:&'a Path,

	Tag:&'static str,
) -> impl FnOnce(&mut Build) -> Result<usize, String> + 'a {

	move |Directives| {
		Calls.fetch_add(1, Ordering::SeqCst);

		Directives.Watch("Configuration/Source/Model/Input.rs");

		Directives.Warn("model fallback");

		std::fs::create_dir_all(Generated).map_err(|Each| Each.to_string())?;

		std::fs::write(Generated.join("Model.rs"), format!("// model {Tag}\n"))
			.map_err(|Each| Each.to_string())?;

		Ok(1)
	}
}

/// Run one model stage against a fresh directive record.
fn Once(
	Context:&Reactor::Context,

	Stage:&str,

	Knowledge:&Path,

	Slots:&[Slot],

	Extra:&str,

	Execute:impl FnOnce(&mut Build) -> Result<usize, String>,
) -> (Result<usize, String>, Build) {

	let mut Directives = Build::New();

	let Answer = Run_With(
		Context,

		Stage,

		Knowledge,

		Slots,

		Extra,

		&mut Directives,

		Execute,
	);

	(Answer, Directives)
}

/// The record path of one stage inside the cache directory.
fn Record_Path(Context:&Reactor::Context, Stage:&str) -> PathBuf {

	Context.Dir.join(format!("{Stage}.rec"))
}

/// The recorded digest of the `Model.rs` output row.
fn Output_Digest(Context:&Reactor::Context, Stage:&str) -> String {

	let Text =
		std::fs::read_to_string(Record_Path(Context, Stage)).expect("record");

	Text.lines()
		.find_map(|Line| {
			let Parts:Vec<&str> = Line.split('\t').collect();

			match Parts.len() == 5
				&& Parts[0] == "out"
				&& Parts[2] == "Model.rs"
			{
				true => Some(Parts[4].to_string()),

				false => None,
			}
		})
		.expect("out row")
}

/// Sorted names of every file under the blob directory.
fn Blob_Names(Context:&Reactor::Context) -> Vec<String> {

	let Ok(Entries) = std::fs::read_dir(Context.Dir.join("blobs")) else {
		return Vec::new();
	};

	let mut Names:Vec<String> = Entries
		.flatten()
		.map(|Entry| Entry.file_name().to_string_lossy().to_string())
		.collect();

	Names.sort();

	Names
}

#[test]
fn Hit_Skips_Execute_Replays_Directives_And_Repairs() {

	let Temp = Temp::New("hit");

	let (Context, Knowledge) = Fixture(&Temp);

	let Slots = Slots();

	let Calls = AtomicUsize::new(0);

	let (First, First_Directives) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "v1"),
	);

	assert_eq!(First, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	assert_eq!(
		First_Directives.Rerun,

		vec!["Configuration/Source/Model/Input.rs"]
	);

	assert_eq!(First_Directives.Warning, vec!["model fallback"]);

	let Expected = b"// model v1\n".to_vec();

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("output"),

		Expected
	);

	assert!(Record_Path(&Context, "model-test").is_file());

	let Digest = Output_Digest(&Context, "model-test");

	assert!(Context.Dir.join("blobs").join(&Digest).is_file());

	assert!(
		!Context.Dir.join(".land-registry-cache.lock").exists(),

		"the lock must be released after cache work"
	);

	let (Second, Second_Directives) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "SHOULD-NOT-RUN"),
	);

	assert_eq!(Second, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 1, "hit must skip Execute");

	assert_eq!(Second_Directives, First_Directives);

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("output"),

		Expected
	);

	// A tampered output is repaired from the verified blob without Execute.
	std::fs::write(Context.Generated.join("Model.rs"), "tampered")
		.expect("tamper");

	let (Third, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "SHOULD-NOT-RUN"),
	);

	assert_eq!(Third, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("repaired"),

		Expected
	);

	// A deleted output is repaired from the same blob.
	std::fs::remove_file(Context.Generated.join("Model.rs")).expect("delete");

	let (Fourth, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "SHOULD-NOT-RUN"),
	);

	assert_eq!(Fourth, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("repaired"),

		Expected
	);
}

#[test]
fn Extra_Store_And_Corrupt_State_Miss() {

	let Temp = Temp::New("miss");

	let (Context, Knowledge) = Fixture(&Temp);

	let Slots = Slots();

	let Calls = AtomicUsize::new(0);

	let (First, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "v1"),
	);

	assert_eq!(First, Ok(1));

	// A changed Model input fingerprint invalidates the record.
	let (Second, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v2",

		Execute(&Calls, &Context.Generated, "v2"),
	);

	assert_eq!(Second, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 2, "extra change must miss");

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("output"),

		b"// model v2\n"
	);

	// A changed store invalidates the record.
	Temp.Write("Knowledge.redb", "store-v2");

	let (Third, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v2",

		Execute(&Calls, &Context.Generated, "v3"),
	);

	assert_eq!(Third, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 3, "store change must miss");

	// A corrupt record misses and is rewritten.
	let Record_At = Record_Path(&Context, "model-test");

	let mut Text = std::fs::read_to_string(&Record_At).expect("record");

	Text.push_str("garbage\n");

	std::fs::write(&Record_At, Text).expect("corrupt");

	let (Fourth, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v2",

		Execute(&Calls, &Context.Generated, "v4"),
	);

	assert_eq!(Fourth, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 4, "corrupt record must miss");

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("output"),

		b"// model v4\n"
	);

	// A missing blob plus a missing output cannot repair: Execute runs.
	let Digest = Output_Digest(&Context, "model-test");

	std::fs::remove_file(Context.Dir.join("blobs").join(&Digest))
		.expect("remove blob");

	std::fs::remove_file(Context.Generated.join("Model.rs"))
		.expect("remove output");

	let (Fifth, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v2",

		Execute(&Calls, &Context.Generated, "v5"),
	);

	assert_eq!(Fifth, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 5, "missing blob must miss");

	// A tampered blob plus a missing output also misses.
	let Digest = Output_Digest(&Context, "model-test");

	std::fs::write(Context.Dir.join("blobs").join(&Digest), "corrupt blob")
		.expect("tamper blob");

	std::fs::remove_file(Context.Generated.join("Model.rs"))
		.expect("remove output");

	let (Sixth, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v2",

		Execute(&Calls, &Context.Generated, "v6"),
	);

	assert_eq!(Sixth, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 6, "tampered blob must miss");

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("output"),

		b"// model v6\n"
	);
}

#[test]
fn Flagged_Fallback_Is_Not_Recorded() {

	let Temp = Temp::New("flagged");

	let (Context, Knowledge) = Fixture(&Temp);

	let Slots = Slots();

	let Calls = AtomicUsize::new(0);

	// A pre-existing output must not be captured by a non-emitting fallback.
	std::fs::write(Context.Generated.join("Model.rs"), "// existing\n")
		.expect("preexisting");

	for _ in 0..2 {
		let mut Directives = Build::New();

		assert_eq!(
			Run_With_Flagged(
				&Context,

				EDITOR_STAGE,

				&Knowledge,

				&Slots,

				"extra",

				&mut Directives,

				|Directives| {
					Calls.fetch_add(1, Ordering::SeqCst);

					Directives.Watch("Configuration/Source/Model/Input.rs");

					Ok((0, false))
				},
			),

			Ok(0)
		);
	}

	assert_eq!(Calls.load(Ordering::SeqCst), 2);

	assert!(!Record_Path(&Context, EDITOR_STAGE).exists());

	assert_eq!(
		std::fs::read_to_string(Context.Generated.join("Model.rs"))
			.expect("existing"),

		"// existing\n"
	);

	// An emitting run records.
	let mut Directives = Build::New();

	assert_eq!(
		Run_With_Flagged(
			&Context,

			EDITOR_STAGE,

			&Knowledge,

			&Slots,

			"extra",

			&mut Directives,

			|Directives| {
				Calls.fetch_add(1, Ordering::SeqCst);

				Directives.Watch("Configuration/Source/Model/Input.rs");

				std::fs::write(
					Context.Generated.join("Model.rs"),

					"// emitted\n",
				)
				.map_err(|Each| Each.to_string())?;

				Ok((0, true))
			},
		),

		Ok(0)
	);

	assert_eq!(Calls.load(Ordering::SeqCst), 3);

	assert!(Record_Path(&Context, EDITOR_STAGE).is_file());

	// The next run hits even though the closure would report non-cacheable.
	let mut Directives = Build::New();

	assert_eq!(
		Run_With_Flagged(
			&Context,

			EDITOR_STAGE,

			&Knowledge,

			&Slots,

			"extra",

			&mut Directives,

			|_| {
				Calls.fetch_add(1, Ordering::SeqCst);

				Ok((0, false))
			},
		),

		Ok(0)
	);

	assert_eq!(Calls.load(Ordering::SeqCst), 3, "hit skips the fallback");

	assert_eq!(
		std::fs::read_to_string(Context.Generated.join("Model.rs"))
			.expect("emitted"),

		"// emitted\n"
	);
}

#[test]
fn Lock_Contention_Falls_Back_And_Stale_Lock_Is_Stolen() {

	let Temp = Temp::New("lock");

	let (Context, Knowledge) = Fixture(&Temp);

	let Slots = Slots();

	let Calls = AtomicUsize::new(0);

	std::fs::create_dir_all(&Context.Dir).expect("cache dir");

	let Lock_At = Context.Dir.join(".land-registry-cache.lock");

	std::fs::write(&Lock_At, "other-process\n").expect("foreign lock");

	// A fresh foreign lock makes the cache wait its bounded time and miss.
	let mut Contended = Context.clone();

	Contended.Limits.Lock_Wait = Duration::from_millis(30);

	let (First, _) = Once(
		&Contended,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "v1"),
	);

	assert_eq!(First, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	assert_eq!(
		std::fs::read_to_string(&Lock_At).expect("foreign lock kept"),

		"other-process\n"
	);

	assert!(!Record_Path(&Contended, "model-test").exists());

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("output"),

		b"// model v1\n"
	);

	// A lock older than the stale threshold is stolen and the miss recorded.
	let mut Stale = Context.clone();

	Stale.Limits.Lock_Stale = Duration::ZERO;

	let (Second, _) = Once(
		&Stale,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "v2"),
	);

	assert_eq!(Second, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 2);

	assert!(Record_Path(&Stale, "model-test").is_file());

	assert!(!Lock_At.exists(), "stale lock replaced and then released");

	// The next run with a normal context hits the record just captured.
	let (Third, _) = Once(
		&Context,

		"model-test",

		&Knowledge,

		&Slots,

		"extra-v1",

		Execute(&Calls, &Context.Generated, "SHOULD-NOT-RUN"),
	);

	assert_eq!(Third, Ok(1));

	assert_eq!(Calls.load(Ordering::SeqCst), 2);

	assert_eq!(
		std::fs::read(Context.Generated.join("Model.rs")).expect("output"),

		b"// model v2\n"
	);
}

#[test]
fn Collection_Evicts_Records_And_Unreferenced_Blobs() {

	let Temp = Temp::New("collect");

	let (mut Context, Knowledge) = Fixture(&Temp);

	let Slots = Slots();

	let Calls = AtomicUsize::new(0);

	for Tag in ["a", "b", "c"] {
		let Stage = format!("model-{Tag}");

		let (Answer, _) = Once(
			&Context,

			&Stage,

			&Knowledge,

			&Slots,

			"extra",

			Execute(&Calls, &Context.Generated, Tag),
		);

		assert_eq!(Answer, Ok(1));
	}

	assert_eq!(Blob_Names(&Context).len(), 3);

	let Orphan = Context.Dir.join("blobs").join("a".repeat(64));

	std::fs::write(&Orphan, "orphan blob").expect("orphan blob");

	// One record allowed: recording model-d evicts a, b and c plus their blobs.
	Context.Limits.Max_Records = 1;

	let (Answer, _) = Once(
		&Context,

		"model-d",

		&Knowledge,

		&Slots,

		"extra",

		Execute(&Calls, &Context.Generated, "d"),
	);

	assert_eq!(Answer, Ok(1));

	assert!(!Orphan.exists(), "unreferenced blob must be pruned");

	for Stage in ["model-a", "model-b", "model-c"] {
		assert!(!Record_Path(&Context, Stage).exists(), "{Stage} evicted");
	}

	assert!(Record_Path(&Context, "model-d").is_file());

	assert_eq!(Blob_Names(&Context), vec![Output_Digest(&Context, "model-d")]);

	// A one-byte budget evicts every older record but keeps the current one.
	Context.Limits.Max_Records = 64;

	Context.Limits.Max_Bytes = Some(1);

	let (Answer, _) = Once(
		&Context,

		"model-e",

		&Knowledge,

		&Slots,

		"extra",

		Execute(&Calls, &Context.Generated, "e"),
	);

	assert_eq!(Answer, Ok(1));

	assert!(!Record_Path(&Context, "model-d").exists());

	assert!(Record_Path(&Context, "model-e").is_file());

	assert_eq!(Blob_Names(&Context), vec![Output_Digest(&Context, "model-e")]);

	// A zero age limit evicts every older record and keeps the current one.
	Context.Limits.Max_Bytes = None;

	Context.Limits.Max_Age = Some(Duration::ZERO);

	let (Answer, _) = Once(
		&Context,

		"model-f",

		&Knowledge,

		&Slots,

		"extra",

		Execute(&Calls, &Context.Generated, "f"),
	);

	assert_eq!(Answer, Ok(1));

	assert!(!Record_Path(&Context, "model-e").exists());

	assert!(Record_Path(&Context, "model-f").is_file());

	assert_eq!(Blob_Names(&Context), vec![Output_Digest(&Context, "model-f")]);
}

#[test]
fn Concurrent_Runs_Keep_Records_And_Blobs_Valid() {

	let Temp = Temp::New("concurrent");

	let (mut Context, Knowledge) = Fixture(&Temp);

	Context.Limits.Lock_Wait = Duration::from_secs(2);

	let Context = std::sync::Arc::new(Context);

	let Calls = std::sync::Arc::new(AtomicUsize::new(0));

	let mut Handles = Vec::new();

	for Index in 0..4usize {
		let Context = Context.clone();

		let Knowledge = Knowledge.clone();

		let Calls = Calls.clone();

		Handles.push(std::thread::spawn(move || {
			let Stage = format!("model-concurrent-{Index}");

			let Output = format!("Model{Index}.rs");

			let OutputKey:&'static str =
				Box::leak(Output.clone().into_boxed_str());

			let Slots = vec![(Place::Generated, OutputKey)];

			for Round in 0..2 {
				let Generated = Context.Generated.clone();

				let mut Directives = Build::New();

				assert_eq!(
					Run_With(
						&Context,

						&Stage,

						&Knowledge,

						&Slots,

						"extra-concurrent",

						&mut Directives,

						|Directives| {
							Calls.fetch_add(1, Ordering::SeqCst);

							Directives
								.Watch("Configuration/Source/Model/Input.rs");

							std::fs::create_dir_all(&Generated)
								.map_err(|Each| Each.to_string())?;

							std::fs::write(
								Generated.join(&Output),

								format!(
									"// concurrent {Index} round {Round}\n"
								),
							)
							.map_err(|Each| Each.to_string())?;

							Ok(1)
						},
					),

					Ok(1)
				);
			}

			assert_eq!(
				std::fs::read(Context.Generated.join(&Output)).expect("output"),

				format!("// concurrent {Index} round 0\n").into_bytes(),

				"the second round must hit and keep round 0 bytes"
			);

			Context.Dir.join(format!("{Stage}.rec"))
		}));
	}

	let Records:Vec<PathBuf> = Handles
		.into_iter()
		.map(|Handle| Handle.join().expect("thread"))
		.collect();

	assert_eq!(
		Calls.load(Ordering::SeqCst),

		4,

		"one miss per thread; the second run hits"
	);

	for Path in &Records {
		let Text = std::fs::read_to_string(Path).expect("record");

		assert!(Text.starts_with("# land-registry-cache record v1\n"));

		assert!(Text.contains("out\tG\t"));
	}

	let Blobs = Blob_Names(&Context);

	assert_eq!(Blobs.len(), 4);

	for Name in Blobs {
		assert!(
			Name.len() == 64
				&& Name.bytes().all(|Each| {
					Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each)
				})
		);
	}

	assert!(!Context.Dir.join(".land-registry-cache.lock").exists());
}
