use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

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
			"land-registry-reactor-test-{}-{}-{Name}",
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
			"ws/Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Registry.rs",

			"pub mod Registry;\n",
		);

		Workspace
	}
}

impl Drop for Temp {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// A complete fixture: cache context, store file and output directories.
fn Fixture(Temp:&Temp) -> (Context, PathBuf) {
	let Workspace = Temp.Workspace();

	let Generated = Temp.Path("generated");

	let Out = Temp.Path("out");

	std::fs::create_dir_all(&Generated).expect("generated");

	std::fs::create_dir_all(Out.join("Expanded")).expect("expanded");

	let Knowledge = Temp.Write("Knowledge.redb", "store-v1");

	(
		Context {
			Dir:Temp.Path("cache"),

			Workspace,

			Generated,

			Expanded:Out.join("Expanded"),

			Limits:Limits::default(),

			Clock:Arc::new(Hosted::Time::System_Clock::New()),
		},
		Knowledge,
	)
}

/// The four output slots used by the synthetic settle stage.
fn Slots() -> Vec<Slot> {
	vec![
		(Place::Generated, "A.rs"),
		(Place::Generated, "B.rs"),
		(Place::Expanded, "A.rs"),
		(Place::Expanded, "B.rs"),
	]
}

/// A synthetic emitter that writes four files and adds two directives.
fn Execute<'a>(
	Calls:&'a AtomicUsize,

	Generated:&'a Path,

	Expanded:&'a Path,

	Tag:&'static str,
) -> impl FnOnce(&mut Build) -> Result<usize, String> + 'a {
	move |Directives| {
		Calls.fetch_add(1, Ordering::SeqCst);

		Directives.Watch("../../Target/Knowledge.redb");

		Directives.Warn("route fallback");

		std::fs::create_dir_all(Generated).map_err(|Each| Each.to_string())?;

		std::fs::create_dir_all(Expanded).map_err(|Each| Each.to_string())?;

		std::fs::write(
			Generated.join("A.rs"),
			format!("// template A {Tag}\n"),
		)
		.map_err(|Each| Each.to_string())?;

		std::fs::write(
			Generated.join("B.rs"),
			format!("// template B {Tag}\n"),
		)
		.map_err(|Each| Each.to_string())?;

		std::fs::write(Expanded.join("A.rs"), format!("// expanded A {Tag}\n"))
			.map_err(|Each| Each.to_string())?;

		std::fs::write(Expanded.join("B.rs"), format!("// expanded B {Tag}\n"))
			.map_err(|Each| Each.to_string())?;

		Ok(2)
	}
}

/// Run one stage against a fresh directive record.
fn Once(
	Context:&Context,

	Knowledge:&Path,

	Slots:&[Slot],

	Execute:impl FnOnce(&mut Build) -> Result<usize, String>,
) -> (Result<usize, String>, Build) {
	let mut Directives = Build::New();

	let Answer =
		Run_With(Context, "settle", Knowledge, Slots, &mut Directives, Execute);

	(Answer, Directives)
}

/// A 64-character hex digest for a literal digit.
fn Digest(Ch:char) -> String { Ch.to_string().repeat(64) }

#[test]
fn Digest_Known_Vector_And_Stability() {
	assert_eq!(
		Hosted::Digest::Bytes::Fn(b"abc"),
		"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
	);

	assert_eq!(
		Hosted::Digest::Bytes::Fn(b"abc"),
		Hosted::Digest::Bytes::Fn(b"abc")
	);

	assert_ne!(
		Hosted::Digest::Bytes::Fn(b"abc"),
		Hosted::Digest::Bytes::Fn(b"abd")
	);
}

#[test]
fn Store_Fingerprint_Tracks_Size_Head_And_Tail() {
	let Temp = Temp::New("store");

	let At = Temp.Write("store.redb", "redb-header-0001");

	let First = Store_Fingerprint(&At).expect("fingerprint");

	assert_eq!(First, Store_Fingerprint(&At).expect("again"));

	assert_eq!(First.len(), 64);

	Temp.Write("store.redb", "redb-header-0002");

	assert_ne!(First, Store_Fingerprint(&At).expect("changed"));

	// A store larger than the sample window changes its tail only.
	let mut Big = vec![b'A'; 200 * 1024];

	Big[0] = b'H';

	std::fs::write(&At, &Big).expect("big store");

	let Big_First = Store_Fingerprint(&At).expect("big");

	let Last = Big.len() - 1;

	Big[Last] = b'Z';

	std::fs::write(&At, &Big).expect("big changed");

	let Big_Second = Store_Fingerprint(&At).expect("big changed");

	assert_ne!(Big_First, Big_Second);

	Big.pop();

	std::fs::write(&At, &Big).expect("big shorter");

	assert_ne!(Big_Second, Store_Fingerprint(&At).expect("shorter"));

	assert!(Store_Fingerprint(&Temp.Path("absent.redb")).is_none());
}

#[test]
fn Source_Fingerprint_Tracks_Generator_Sources_Only() {
	let Temp = Temp::New("source");

	let Workspace = Temp.Workspace();

	let First = Source_Fingerprint(&Workspace).expect("source fingerprint");

	assert_eq!(First.len(), 64);

	assert_eq!(
		First,
		Source_Fingerprint(&Workspace).expect("stable source fingerprint")
	);

	Temp.Write("ws/Substrate/Constructive/Source/Test/Ignored.rs", "test\n");

	assert_eq!(
		First,
		Source_Fingerprint(&Workspace).expect("ignored test tree"),
		"Test trees are not generator inputs"
	);

	Temp.Write(
		"ws/Substrate/Constructive/Source/Render.rs",
		"pub fn Render() -> &'static str { \"v2\" }\n",
	);

	let Second = Source_Fingerprint(&Workspace).expect("changed source");

	assert_ne!(First, Second);

	Temp.Write("ws/Cargo.lock", "version = 5\n");

	assert_ne!(
		Second,
		Source_Fingerprint(&Workspace).expect("changed manifest")
	);
}

#[test]
fn Source_Fingerprint_Refuses_Unreadable_Tree_And_Keeps_Absent_Tree_Empty() {
	let Temp = Temp::New("unreadable");

	let Workspace = Temp.Workspace();

	// An absent extra tree contributes no files and stays keyable.
	assert!(Extra_Fingerprint(&Workspace, &["Absent/Source"], &[]).is_ok());

	// A present path that is not a readable tree refuses the key.
	Temp.Write("ws/Blocked", "not a directory");

	assert!(Extra_Fingerprint(&Workspace, &["Blocked"], &[]).is_err());

	// A non-directory Substrate entry refuses the generator source key.
	let Broken = Temp.Path("broken-ws");

	Temp.Write("broken-ws/Substrate", "not a directory");

	assert!(Source_Fingerprint(&Broken).is_err());

	// Key construction turns the unreadable tree into no key at all.
	let (mut Context, Knowledge) = Fixture(&Temp);

	Context.Workspace = Broken;

	let Slots = vec![(Place::Generated, "A.rs".to_string())];

	assert!(
		Key_Of("settle", &Knowledge, &Context.Workspace, &Slots).is_none(),
		"an unreadable source tree must not yield a cache key"
	);
}

#[test]
fn Key_Tracks_Stage_Store_Sources_And_Layout() {
	let Temp = Temp::New("key");

	let (Context, Knowledge) = Fixture(&Temp);

	let Slots = vec![
		(Place::Generated, "A.rs".to_string()),
		(Place::Expanded, "A.rs".to_string()),
	];

	let First =
		Key_Of("settle", &Knowledge, &Context.Workspace, &Slots).expect("key");

	assert_eq!(First.len(), 64);

	assert_eq!(
		First,
		Key_Of("settle", &Knowledge, &Context.Workspace, &Slots)
			.expect("again")
	);

	assert_ne!(
		First,
		Key_Of("route-registration", &Knowledge, &Context.Workspace, &Slots)
			.expect("stage")
	);

	assert_ne!(
		First,
		Key_Of(
			"settle",
			&Knowledge,
			&Context.Workspace,
			&vec![
				(Place::Generated, "B.rs".to_string()),
				(Place::Expanded, "A.rs".to_string()),
			]
		)
		.expect("layout")
	);

	assert_ne!(
		First,
		Key_Of(
			"settle",
			&Knowledge,
			&Context.Workspace,
			&vec![
				(Place::Expanded, "A.rs".to_string()),
				(Place::Generated, "A.rs".to_string()),
			]
		)
		.expect("place")
	);

	Temp.Write("Knowledge.redb", "store-v2");

	assert_ne!(
		First,
		Key_Of("settle", &Knowledge, &Context.Workspace, &Slots)
			.expect("store")
	);

	assert!(
		Key_Of("settle", &Temp.Path("absent.redb"), &Context.Workspace, &Slots)
			.is_none()
	);
}

#[test]
fn Record_Round_Trips_And_Rejects_Malformed_Rows() {
	let Record = Record {
		Key:Digest('a'),

		Result:7,

		Rerun:vec![
			"../../Target/Knowledge.redb".to_string(),
			"odd\\path\twith\nnewline".to_string(),
		],

		Warnings:vec!["route fallback".to_string(), "a\tb\\c\rd".to_string()],

		Outputs:vec![
			Output {
				Place:Place::Generated,

				Name:"A.rs".to_string(),

				Size:12,

				Digest:Digest('b'),
			},
			Output {
				Place:Place::Expanded,

				Name:"A.rs".to_string(),

				Size:13,

				Digest:Digest('c'),
			},
		],
	};

	let Text = Render_Record(&Record);

	assert_eq!(Parse_Record(&Text), Some(Record));

	assert_eq!(Parse_Record(&Text), Parse_Record(&Text));

	let Good = Text.clone();

	let Mutations = [
		"garbage\n".to_string(),
		"out\tG\t../Escape.rs\t1\t".to_string() + &Digest('a') + "\n",
		"out\tG\tsub/A.rs\t1\t".to_string() + &Digest('a') + "\n",
		"out\tX\tA.rs\t1\t".to_string() + &Digest('a') + "\n",
		"out\tG\tA.rs\tx\t".to_string() + &Digest('a') + "\n",
		"out\tG\tA.rs\t1\t".to_string() + &"z".repeat(64) + "\n",
		"out\tG\tA.rs\t1\t".to_string() + &Digest('a') + "\textra\n",
		"rerun\tbad\\qescape\n".to_string(),
		"key\t".to_string() + &Digest('a') + "\n",
		"result\tnot-a-number\n".to_string(),
	];

	for Mutation in Mutations {
		assert_eq!(
			Parse_Record(&format!("{Good}{Mutation}")),
			None,
			"mutation must reject: {Mutation:?}"
		);
	}

	assert_eq!(
		Parse_Record(&format!("{Good}out\tG\tA.rs\t1\t{}\n", Digest('d'))),
		None,
		"duplicate output name"
	);

	assert_eq!(Parse_Record(""), None, "missing key/result/outputs");

	assert_eq!(
		Parse_Record(&format!("key\t{}\nresult\t1\n", Digest('a'))),
		None,
		"no outputs"
	);

	assert_eq!(Parse_Record("# comment only\n"), None);
}

#[test]
fn Escape_Unescape_And_Names() {
	for Value in [
		"plain",
		"tab\there",
		"line\nbreak",
		"carriage\rreturn",
		"back\\slash",
		"mix\t\n\r\\",
	] {
		assert_eq!(
			Hosted::Escape::Record::Unescape(&Hosted::Escape::Record::Fn(
				Value
			))
			.as_deref(),
			Some(Value)
		);
	}

	assert_eq!(Hosted::Escape::Record::Unescape("bad\\q"), None);

	assert_eq!(Hosted::Escape::Record::Unescape("trailing\\"), None);

	for Good in ["A.rs", "Settlement.rs", "Routes.rs", "a-b_c.1"] {
		assert!(Valid_Name(Good), "{Good}");
	}

	for Bad in [
		"",
		".",
		"..",
		"../A.rs",
		"sub/A.rs",
		"sub\\A.rs",
		"C:A.rs",
		"a\tb",
		"a\nb",
		"a\rb",
		"a\0b",
	] {
		assert!(!Valid_Name(Bad), "{Bad:?}");
	}

	assert!(Hosted::Digest::Is_Canonical::Fn(&Digest('a')));

	assert!(!Hosted::Digest::Is_Canonical::Fn(&"A".repeat(64)));

	assert!(!Hosted::Digest::Is_Canonical::Fn(&"a".repeat(63)));

	assert!(!Hosted::Digest::Is_Canonical::Fn(&"g".repeat(64)));
}

#[test]
fn Hit_Skips_Execute_And_Replays_Directives() {
	let Temp = Temp::New("hit");

	let (Context, Knowledge) = Fixture(&Temp);

	let Slots = Slots();

	let Calls = AtomicUsize::new(0);

	let (First, First_Directives) = Once(
		&Context,
		&Knowledge,
		&Slots,
		Execute(&Calls, &Context.Generated, &Context.Expanded, "v1"),
	);

	assert_eq!(First, Ok(2));

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	assert_eq!(First_Directives.Rerun, vec!["../../Target/Knowledge.redb"]);

	assert_eq!(First_Directives.Warning, vec!["route fallback"]);

	let Record = Read_Record(&Context, "settle").expect("record");

	assert_eq!(Record.Outputs.len(), 4);

	assert_eq!(Record.Result, 2);

	assert_eq!(Record.Rerun, vec!["../../Target/Knowledge.redb"]);

	assert_eq!(Record.Warnings, vec!["route fallback"]);

	let (Second, Second_Directives) = Once(
		&Context,
		&Knowledge,
		&Slots,
		Execute(
			&Calls,
			&Context.Generated,
			&Context.Expanded,
			"SHOULD-NOT-RUN",
		),
	);

	assert_eq!(Second, Ok(2));

	assert_eq!(Calls.load(Ordering::SeqCst), 1, "hit must skip Execute");

	assert_eq!(Second_Directives, First_Directives);

	assert_eq!(
		std::fs::read_to_string(Context.Generated.join("A.rs")).expect("A"),
		"// template A v1\n"
	);

	assert_eq!(
		std::fs::read_to_string(Context.Expanded.join("B.rs")).expect("B"),
		"// expanded B v1\n"
	);

	// A pre-existing directive is deduplicated, not repeated.
	let mut Preexisting = Build::New();

	Preexisting.Watch("../../Target/Knowledge.redb");

	assert_eq!(
		Run_With(
			&Context,
			"settle",
			&Knowledge,
			&Slots,
			&mut Preexisting,
			Execute(
				&Calls,
				&Context.Generated,
				&Context.Expanded,
				"SHOULD-NOT-RUN",
			),
		),
		Ok(2)
	);

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	assert_eq!(
		Preexisting.Rerun,
		vec!["../../Target/Knowledge.redb".to_string()]
	);

	assert_eq!(Preexisting.Warning, vec!["route fallback".to_string()]);
}

#[test]
fn Hit_Repairs_Missing_And_Tampered_Outputs_And_New_Out_Directory() {
	let Temp = Temp::New("repair");

	let (Context, Knowledge) = Fixture(&Temp);

	let Slots = Slots();

	let Calls = AtomicUsize::new(0);

	let (First, _) = Once(
		&Context,
		&Knowledge,
		&Slots,
		Execute(&Calls, &Context.Generated, &Context.Expanded, "v1"),
	);

	assert_eq!(First, Ok(2));

	// Delete one template and tamper with one expanded output.
	std::fs::remove_file(Context.Generated.join("B.rs")).expect("delete");

	std::fs::write(Context.Expanded.join("A.rs"), "tampered").expect("tamper");

	let (Second, _) = Once(
		&Context,
		&Knowledge,
		&Slots,
		Execute(
			&Calls,
			&Context.Generated,
			&Context.Expanded,
			"SHOULD-NOT-RUN",
		),
	);

	assert_eq!(Second, Ok(2));

	assert_eq!(Calls.load(Ordering::SeqCst), 1, "repair must skip Execute");

	assert_eq!(
		std::fs::read_to_string(Context.Generated.join("B.rs")).expect("B"),
		"// template B v1\n"
	);

	assert_eq!(
		std::fs::read_to_string(Context.Expanded.join("A.rs")).expect("A"),
		"// expanded A v1\n"
	);

	// A feature-set change moves OUT_DIR: expanded outputs are re-materialized
	// from blobs while the templates stay untouched.
	let New_Out = Temp.Path("out-new/Expanded");

	let New_Context = Context {
		Dir:Context.Dir.clone(),

		Workspace:Context.Workspace.clone(),

		Generated:Context.Generated.clone(),

		Expanded:New_Out.clone(),

		Limits:Context.Limits,

		Clock:Context.Clock.clone(),
	};

	let (Third, _) = Once(
		&New_Context,
		&Knowledge,
		&Slots,
		Execute(
			&Calls,
			&New_Context.Generated,
			&New_Context.Expanded,
			"SHOULD-NOT-RUN",
		),
	);

	assert_eq!(Third, Ok(2));

	assert_eq!(Calls.load(Ordering::SeqCst), 1, "new OUT_DIR is a repair hit");

	assert_eq!(
		std::fs::read_to_string(New_Out.join("A.rs")).expect("new A"),
		"// expanded A v1\n"
	);

	assert_eq!(
		std::fs::read_to_string(New_Out.join("B.rs")).expect("new B"),
		"// expanded B v1\n"
	);
}

#[test]
fn Corrupt_Record_Or_Missing_Blob_Falls_Back_To_Execute() {
	let Temp = Temp::New("fallback");

	let (Context, Knowledge) = Fixture(&Temp);

	let Slots = Slots();

	let Calls = AtomicUsize::new(0);

	let (First, _) = Once(
		&Context,
		&Knowledge,
		&Slots,
		Execute(&Calls, &Context.Generated, &Context.Expanded, "v1"),
	);

	assert_eq!(First, Ok(2));

	// Corrupt record: a miss executes and rewrites a good record.
	let Record_At = Record_Path(&Context, "settle");

	let mut Text = std::fs::read_to_string(&Record_At).expect("record");

	Text.push_str("garbage\n");

	std::fs::write(&Record_At, Text).expect("corrupt");

	let (Second, _) = Once(
		&Context,
		&Knowledge,
		&Slots,
		Execute(&Calls, &Context.Generated, &Context.Expanded, "v2"),
	);

	assert_eq!(Second, Ok(2));

	assert_eq!(Calls.load(Ordering::SeqCst), 2, "corrupt record must miss");

	assert_eq!(
		std::fs::read_to_string(Context.Generated.join("A.rs")).expect("A"),
		"// template A v2\n"
	);

	assert!(Read_Record(&Context, "settle").is_some());

	// Missing blob plus missing output: cannot repair, so Execute runs.
	let Record = Read_Record(&Context, "settle").expect("record");

	std::fs::remove_file(
		Context.Dir.join("blobs").join(
			&Record
				.Outputs
				.iter()
				.find(|Each| {
					Each.Place == Place::Generated && Each.Name == "B.rs"
				})
				.expect("B output")
				.Digest,
		),
	)
	.expect("remove blob");

	std::fs::remove_file(Context.Generated.join("B.rs")).expect("remove B");

	let (Third, _) = Once(
		&Context,
		&Knowledge,
		&Slots,
		Execute(&Calls, &Context.Generated, &Context.Expanded, "v3"),
	);

	assert_eq!(Third, Ok(2));

	assert_eq!(Calls.load(Ordering::SeqCst), 3, "missing blob must miss");

	assert_eq!(
		std::fs::read_to_string(Context.Generated.join("B.rs")).expect("B"),
		"// template B v3\n"
	);
}

#[test]
fn Store_And_Source_Changes_Miss_And_Errors_Do_Not_Record() {
	let Temp = Temp::New("invalidate");

	let (Context, Knowledge) = Fixture(&Temp);

	let Slots = Slots();

	let Calls = AtomicUsize::new(0);

	let (First, _) = Once(
		&Context,
		&Knowledge,
		&Slots,
		Execute(&Calls, &Context.Generated, &Context.Expanded, "v1"),
	);

	assert_eq!(First, Ok(2));

	Temp.Write("Knowledge.redb", "store-v2");

	let (Second, _) = Once(
		&Context,
		&Knowledge,
		&Slots,
		Execute(&Calls, &Context.Generated, &Context.Expanded, "v2"),
	);

	assert_eq!(Second, Ok(2));

	assert_eq!(Calls.load(Ordering::SeqCst), 2, "store change must miss");

	Temp.Write(
		"ws/Substrate/Constructive/Source/Render.rs",
		"pub fn Render() -> &'static str { \"v2\" }\n",
	);

	let (Third, _) = Once(
		&Context,
		&Knowledge,
		&Slots,
		Execute(&Calls, &Context.Generated, &Context.Expanded, "v3"),
	);

	assert_eq!(Third, Ok(2));

	assert_eq!(Calls.load(Ordering::SeqCst), 3, "source change must miss");

	let Before = std::fs::read_to_string(Record_Path(&Context, "settle"))
		.expect("record");

	Temp.Write("Knowledge.redb", "store-v3");

	let (Failed, _) = Once(&Context, &Knowledge, &Slots, |_| {
		Err("emitter failed".to_string())
	});

	assert_eq!(Failed, Err("emitter failed".to_string()));

	assert_eq!(
		std::fs::read_to_string(Record_Path(&Context, "settle"))
			.expect("record"),
		Before,
		"a failed stage must not rewrite the record"
	);
}

#[test]
fn Uncacheable_Directives_And_Missing_Outputs_Do_Not_Record() {
	let Temp = Temp::New("nocache");

	let (Context, Knowledge) = Fixture(&Temp);

	let Slots = vec![(Place::Generated, "A.rs")];

	let Calls = AtomicUsize::new(0);

	// The emitter adds a cfg directive: not replayable, so no record is made.
	for _ in 0..2 {
		let (Answer, _) = Once(&Context, &Knowledge, &Slots, |Directives| {
			Calls.fetch_add(1, Ordering::SeqCst);

			Directives.Cfg.push(("feature".to_string(), Some("X".to_string())));

			std::fs::write(Context.Generated.join("A.rs"), "// A\n")
				.map_err(|Each| Each.to_string())?;

			Ok(1)
		});

		assert_eq!(Answer, Ok(1));
	}

	assert_eq!(Calls.load(Ordering::SeqCst), 2);

	assert!(Read_Record(&Context, "settle").is_none());

	// The emitter reports success but writes no output: no record is made.
	let _ = std::fs::remove_file(Context.Generated.join("A.rs"));

	for _ in 0..2 {
		let (Answer, _) = Once(&Context, &Knowledge, &Slots, |_| Ok(1));

		assert_eq!(Answer, Ok(1));
	}

	assert!(Read_Record(&Context, "settle").is_none());
}

#[test]
fn Unwritable_Cache_Still_Runs_And_Succeeds() {
	let Temp = Temp::New("unwritable");

	let (mut Context, Knowledge) = Fixture(&Temp);

	let Slots = Slots();

	// The cache path is an ordinary file, so every cache write fails.
	Temp.Write("cache-blocker", "not a directory");

	Context.Dir = Temp.Path("cache-blocker");

	let Calls = AtomicUsize::new(0);

	let (Answer, Directives) = Once(
		&Context,
		&Knowledge,
		&Slots,
		Execute(&Calls, &Context.Generated, &Context.Expanded, "v1"),
	);

	assert_eq!(Answer, Ok(2));

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	assert_eq!(Directives.Rerun, vec!["../../Target/Knowledge.redb"]);

	assert_eq!(
		std::fs::read_to_string(Context.Generated.join("A.rs")).expect("A"),
		"// template A v1\n"
	);

	let (Again, _) = Once(
		&Context,
		&Knowledge,
		&Slots,
		Execute(&Calls, &Context.Generated, &Context.Expanded, "v2"),
	);

	assert_eq!(Again, Ok(2));

	assert_eq!(Calls.load(Ordering::SeqCst), 2, "no record means a miss");
}

#[test]
fn Layout_Mismatch_In_Record_Falls_Back() {
	let Temp = Temp::New("layout");

	let (Context, Knowledge) = Fixture(&Temp);

	let Slots = Slots();

	let Calls = AtomicUsize::new(0);

	let (First, _) = Once(
		&Context,
		&Knowledge,
		&Slots,
		Execute(&Calls, &Context.Generated, &Context.Expanded, "v1"),
	);

	assert_eq!(First, Ok(2));

	// Keep the record's key but drop one output row: Try_Hit must refuse it.
	let Record = Read_Record(&Context, "settle").expect("record");

	Write_Record(
		&Context,
		"settle",
		&Record { Outputs:Record.Outputs[..3].to_vec(), ..Record },
	);

	let (Second, _) = Once(
		&Context,
		&Knowledge,
		&Slots,
		Execute(&Calls, &Context.Generated, &Context.Expanded, "v2"),
	);

	assert_eq!(Second, Ok(2));

	assert_eq!(Calls.load(Ordering::SeqCst), 2, "layout mismatch must miss");
}
