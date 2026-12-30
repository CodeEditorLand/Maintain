//! # StageCache: Maintain cold/warm stage-cache wiring matrix on scratch roots
//!
//! ## Contract
//!
//! - Each wired Maintain stage is exercised on a temporary Land root: the first
//!   write run is `Miss`/`Cold` and writes its declared outputs, the second run
//!   is `Hit`/`Current` and does not rewrite them, and the recorded marker
//!   carries the stage generator identity and output rows.
//! - `Codegen::Engine::Run::Fn` (the `DirectoryFence` generator): an input
//!   change misses with `Input_Changed`; a `DryRun` configuration change misses
//!   with `Configuration_Changed`; deleting an output and its object misses
//!   with `Output_Missing`; altering an output byte and removing its object
//!   misses with `Output_Changed`; deleting only the file restores it through
//!   `Probe_Restore` as a hit; `LAND_REACTOR_BUILD=0` reports
//!   `Uncached`/`Cache_Disabled` and writes no marker.
//! - `Registry::Projection::Publish`: cold publish returns `Ok(true)` and
//!   publishes the `DerivedGenerationRegistry` rows, the second run returns
//!   `Ok(false)` as `Hit`/`Current`; removing the store misses with
//!   `Output_Missing`; replacing the section rows misses with `Output_Changed`;
//!   a disabled cache reports `Uncached`/`Cache_Disabled` and writes no marker.
//! - `StateAuthority::Publish`: a recorded identity marker hits with `Ok(0)`
//!   and leaves the published `DerivedStateAuthority` section untouched; the
//!   same marker identity explains `Input_Changed`, `Generator_Changed`,
//!   `Configuration_Changed`, `Output_Missing` and `Output_Changed`; the
//!   cache-disabled probe is `Uncached`/`Cache_Disabled` and no marker is
//!   written.
//! - `Implementation::Derive::Rows::Publish`: the recorded marker hits with
//!   `Ok(0)`, the marker identity explains `Configuration_Changed`, and a
//!   disabled cache runs the body instead of accepting the hit and never
//!   rewrites the marker.
//! - `Manual::Run::Fn`: the writing run misses cold and writes the manual tree,
//!   the second run hits and rewrites nothing; `Check`/`DryRun` always render
//!   without consulting or writing the cache; removing the manual tree misses
//!   with `Output_Missing`; editing a generated page misses with
//!   `Output_Changed`; editing a catalog input misses with `Input_Changed`; a
//!   disabled cache reports `Uncached`/`Cache_Disabled` and writes no marker.
//! - `MUST` use temporary directories only, serialize every test and every
//!   environment mutation through one guard, and restore every variable.
//!
//! ## Limits
//!
//! - `StateAuthority::Publish` cannot derive its full matrix on a synthetic
//!   root; the hit path proves the body is skipped, and the cold probe is
//!   asserted directly on the stage identity.
//! - The `Manual` scratch root copies the authored catalog inputs from this
//!   checkout and never touches the repository tree or its stage cache.

#![allow(non_snake_case)]

use std::{
	ffi::OsString,
	path::{Path, PathBuf},
	sync::{
		Mutex,
		atomic::{AtomicUsize, Ordering},
	},
};

use Hosted::Stage::{
	Cache::{Digest_Outputs, Identity, Manager_Of, Marker, Output},
	Cache_Status,
	Record,
	Why_Rebuilt,
};

static SERIAL:Mutex<()> = Mutex::new(());

fn Serial() -> std::sync::MutexGuard<'static, ()> {
	SERIAL.lock().unwrap_or_else(|Each| Each.into_inner())
}

static CAPTURED:Mutex<Vec<Record>> = Mutex::new(Vec::new());

fn Capture(Record:&Record) {
	CAPTURED
		.lock()
		.unwrap_or_else(|Each| Each.into_inner())
		.push(Record.clone());
}

struct Capture_Guard {
	Previous:Option<Hosted::Stage::Sink>,
}

impl Capture_Guard {
	fn Install() -> Self {
		let Previous = Hosted::Stage::Current_Sink();

		Hosted::Stage::Set_Sink(Some(Capture));

		Capture_Guard { Previous }
	}
}

impl Drop for Capture_Guard {
	fn drop(&mut self) { Hosted::Stage::Set_Sink(self.Previous); }
}

fn Clear_Captured() {
	CAPTURED.lock().unwrap_or_else(|Each| Each.into_inner()).clear();
}

fn Last_Stage(Stage:&str) -> Record {
	CAPTURED
		.lock()
		.unwrap_or_else(|Each| Each.into_inner())
		.iter()
		.rev()
		.find(|Each| Each.Stage == Stage)
		.cloned()
		.unwrap_or_else(|| panic!("stage record {Stage} missing"))
}

struct Environment_Guard {
	Name:&'static str,

	Saved:Option<OsString>,
}

impl Environment_Guard {
	fn Set(Name:&'static str, Value:Option<&str>) -> Self {
		let Saved = std::env::var_os(Name);

		// SAFETY: every test in this binary holds Serial() and restores the
		// previous value through Drop before the next test runs.
		unsafe {
			match Value {
				Some(Value) => std::env::set_var(Name, Value),

				None => std::env::remove_var(Name),
			}
		}

		Environment_Guard { Name, Saved }
	}

	fn Isolate(Root:&Path) -> Self {
		Self::Set(
			"LAND_SHARED_CACHE",
			Some(&Root.join("Target/build-reactor").to_string_lossy()),
		)
	}

	fn Disable_Cache() -> Self { Self::Set("LAND_REACTOR_BUILD", Some("0")) }
}

impl Drop for Environment_Guard {
	fn drop(&mut self) {
		// SAFETY: see Environment_Guard::Set.
		unsafe {
			match &self.Saved {
				Some(Value) => std::env::set_var(self.Name, Value),

				None => std::env::remove_var(self.Name),
			}
		}
	}
}

struct Root_Environment_Guard {
	Shared:Environment_Guard,

	Reactor:Option<Environment_Guard>,
}

impl Root_Environment_Guard {
	fn Enabled(Root:&Path) -> Self {
		Root_Environment_Guard {
			Shared:Environment_Guard::Isolate(Root),

			Reactor:Some(Environment_Guard::Set(
				"LAND_REACTOR_BUILD",
				Some("1"),
			)),
		}
	}

	fn Disabled(Root:&Path) -> Self {
		Root_Environment_Guard {
			Shared:Environment_Guard::Isolate(Root),

			Reactor:Some(Environment_Guard::Disable_Cache()),
		}
	}
}

struct Temp {
	Root:PathBuf,
}

impl Temp {
	fn Create(Label:&str) -> Self {
		static NEXT:AtomicUsize = AtomicUsize::new(0);

		let Root = std::env::temp_dir().join(format!(
			"land-maintain-stage-cache-{Label}-{}-{}",
			std::process::id(),
			NEXT.fetch_add(1, Ordering::Relaxed)
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(Root.join("Target"))
			.expect("create temporary root");

		Temp { Root }
	}
}

impl Drop for Temp {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

fn Store_Path(Root:&Path) -> PathBuf { Root.join("Target/Knowledge.redb") }

fn Marker_For(
	Root:&Path,

	Namespace:&str,

	Name:&str,
) -> Option<(Identity, Marker)> {
	let Manager = Manager_Of(Root);

	let Entry = Manager
		.Entries()
		.into_iter()
		.find(|Each| Each.Namespace == Namespace && Each.Name == Name)?;

	let Marker:Marker = serde_json::from_value(Entry.Payload).ok()?;

	let Identity =
		Identity::New(&Entry.Namespace, &Entry.Name, &Marker.Generator)
			.With_Input(&Marker.Input_Digest)
			.With_Configuration(&Marker.Configuration_Digest);

	Some((Identity, Marker))
}

fn Marker_Count(Root:&Path, Namespace:&str, Name:&str) -> usize {
	Manager_Of(Root)
		.Entries()
		.into_iter()
		.filter(|Each| Each.Namespace == Namespace && Each.Name == Name)
		.count()
}

fn Bumped_Generator(Identity:&Identity) -> Identity {
	let mut Bumped = Identity.clone();

	Bumped.Generator.push_str("+next");

	Bumped
}

fn Bumped_Configuration(Identity:&Identity) -> Identity {
	let mut Bumped = Identity.clone();

	Bumped.Configuration_Digest.push_str("+next");

	Bumped
}

fn Bumped_Input(Identity:&Identity) -> Identity {
	let mut Bumped = Identity.clone();

	Bumped.Input_Digest.push_str("+next");

	Bumped
}

fn Probe_Why(Root:&Path, Identity:&Identity) -> (Cache_Status, Why_Rebuilt) {
	let Decision =
		Hosted::Stage::Cache::Probe(&Manager_Of(Root), Identity, |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		});

	(Decision.Cache(), Decision.Why())
}

fn Write_File(Root:&Path, Relative:&str, Text:&str) -> PathBuf {
	let At = Root.join(Relative);

	if let Some(Parent) = At.parent() {
		std::fs::create_dir_all(Parent).expect("create fixture directory");
	}

	std::fs::write(&At, Text).expect("write fixture file");

	At
}

fn Modified(At:&Path) -> std::time::SystemTime {
	std::fs::metadata(At)
		.and_then(|Each| Each.modified())
		.expect("file metadata")
}

fn Assert_Stage(
	Record:&Record,
	Cache:Cache_Status,
	Why:Why_Rebuilt,
	Changed:bool,
) {
	assert_eq!(Record.Cache, Cache, "stage {}", Record.Stage);

	assert_eq!(Record.Why_Rebuilt, Why, "stage {}", Record.Stage);

	assert_eq!(Record.Changed, Changed, "stage {}", Record.Stage);

	assert!(Record.Success, "stage {} failed", Record.Stage);
}

fn Object_Of(Root:&Path, Digest:&str) -> PathBuf {
	Manager_Of(Root).Root().join("objects").join(Digest)
}

fn Remove_Output_Object(Root:&Path, Output:&Output) {
	for At in [
		Object_Of(Root, &Output.Digest),
		Manager_Of(Root).Root().join("trees").join(&Output.Digest),
	] {
		if At.is_file() {
			std::fs::remove_file(&At).expect("remove cached output content");
		}
	}
}

#[test]
fn CodegenDirectoryFenceStageCachesColdWarmAndExplainsChanges() {
	let _Serial = Serial();

	let _Capture = Capture_Guard::Install();

	let Temp = Temp::Create("codegen");

	let Root = &Temp.Root;

	let _Environment = Root_Environment_Guard::Enabled(Root);

	let Operation =
		LibraryMaintain::Codegen::Engine::Verb::Enum::DirectoryFence;

	let Outputs = [
		"Element/Maintain/Configuration/Source/Gate/Shell/Skip.rs",
		"Element/Maintain/Configuration/Source/Run/Lifecycle/Process/Orchestrate/Launch/Watcher/Skip.rs",
		"Element/Exchange/Configuration/Source/Atlas/Skip.rs",
	];

	let Input_Path =
		"Element/Maintain/Runtime/Source/Runtime/Walk/Skip/Build.rs";

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold codegen run"),
		true
	);

	let Cold = Last_Stage("Codegen.DirectoryFence");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Original:Vec<(PathBuf, Vec<u8>)> = Outputs
		.iter()
		.map(|Relative| {
			let At = Root.join(Relative);

			let Bytes = std::fs::read(&At).expect("declared output written");

			assert!(!Bytes.is_empty());

			(At, Bytes)
		})
		.collect();

	let (Identity, Marker) =
		Marker_For(Root, "maintain-codegen", "DirectoryFence")
			.expect("codegen marker");

	assert_eq!(Marker.Generator, "Maintain.Codegen.DirectoryFence@1.0.0");

	assert_eq!(Marker.Outputs.len(), Outputs.len());

	assert!(Marker.Matches(&Identity));

	let Before:Vec<std::time::SystemTime> =
		Original.iter().map(|(At, _)| Modified(At)).collect();

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm codegen run"),
		false
	);

	let Warm = Last_Stage("Codegen.DirectoryFence");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	for (Index, (At, Bytes)) in Original.iter().enumerate() {
		assert_eq!(std::fs::read(At).expect("output readable"), *Bytes);

		assert_eq!(Modified(At), Before[Index], "warm run rewrote output");
	}

	// Input change: the declared input digest changes and the stage misses
	// with Input_Changed; the body reruns but its pre-render cache keeps the
	// output bytes and mtime unchanged.
	Write_File(Root, Input_Path, "// changed declared input\n");

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("input-changed codegen run"),
		false
	);

	let Input_Changed = Last_Stage("Codegen.DirectoryFence");

	Assert_Stage(
		&Input_Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Input_Changed,
		false,
	);

	for (Index, (At, _)) in Original.iter().enumerate() {
		assert_eq!(Modified(At), Before[Index], "input change rewrote output");
	}

	let (Identity, Marker) =
		Marker_For(Root, "maintain-codegen", "DirectoryFence")
			.expect("updated codegen marker");

	// Configuration change: a DryRun probe changes the dry-run configuration
	// digest while inputs and generator stay the same.
	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, true)
			.expect("dry-run codegen run"),
		false
	);

	let Configuration_Changed = Last_Stage("Codegen.DirectoryFence");

	Assert_Stage(
		&Configuration_Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Configuration_Changed,
		false,
	);

	// A DryRun never records: the write marker is still the one above.
	let (After_Dry, _) = Marker_For(Root, "maintain-codegen", "DirectoryFence")
		.expect("marker after dry run");

	assert_eq!(After_Dry, Identity);

	// Generator/owner version change and the stale-identity reasons on the
	// recorded marker identity.
	assert_eq!(
		Probe_Why(Root, &Bumped_Generator(&Identity)),
		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why(Root, &Bumped_Configuration(&Identity)),
		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why(Root, &Bumped_Input(&Identity)),
		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Output deletion with the verified object intact restores the file and
	// hits without running the generator body.
	let First_Output = &Marker.Outputs[0];

	let First_At = Root.join(&First_Output.At);

	std::fs::remove_file(&First_At).expect("delete output");

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("restored codegen run"),
		false
	);

	let Restored = Last_Stage("Codegen.DirectoryFence");

	Assert_Stage(&Restored, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(
		std::fs::read(&First_At).expect("restored output"),
		Original[0].1
	);

	// Output deletion without its object misses with Output_Missing and the
	// generator rewrites the declared output.
	std::fs::remove_file(&First_At).expect("delete output again");

	Remove_Output_Object(Root, First_Output);

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("output-missing codegen run"),
		true
	);

	let Output_Missing = Last_Stage("Codegen.DirectoryFence");

	Assert_Stage(
		&Output_Missing,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Missing,
		true,
	);

	assert_eq!(
		std::fs::read(&First_At).expect("rewritten output"),
		Original[0].1
	);

	// Output byte change without its object misses with Output_Changed and the
	// generator rewrites the declared output.
	std::fs::write(&First_At, b"tampered output\n").expect("tamper output");

	Remove_Output_Object(Root, First_Output);

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("output-changed codegen run"),
		true
	);

	let Output_Changed = Last_Stage("Codegen.DirectoryFence");

	Assert_Stage(
		&Output_Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert_eq!(
		std::fs::read(&First_At).expect("rewritten output"),
		Original[0].1
	);

	// Cache disabled: the body runs, the stage reports Uncached/Cache_Disabled
	// and neither the generator marker nor the pre-render marker is written.
	let Disabled = Temp::Create("codegen-disabled");

	let _Disabled_Environment =
		Root_Environment_Guard::Disabled(&Disabled.Root);

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(
			&Disabled.Root,
			Operation,
			false
		)
		.expect("disabled codegen run"),
		true
	);

	let Disabled_Record = Last_Stage("Codegen.DirectoryFence");

	Assert_Stage(
		&Disabled_Record,
		Cache_Status::Uncached,
		Why_Rebuilt::Cache_Disabled,
		true,
	);

	for Relative in Outputs {
		assert!(Disabled.Root.join(Relative).is_file());
	}

	assert_eq!(
		Marker_Count(&Disabled.Root, "maintain-codegen", "DirectoryFence"),
		0
	);

	assert_eq!(
		Marker_Count(&Disabled.Root, "maintain-codegen-render", Outputs[0]),
		0
	);
}

#[test]
fn RegistryProjectionPublishCachesColdWarmAndOutputChanges() {
	let _Serial = Serial();

	let _Capture = Capture_Guard::Install();

	let Temp = Temp::Create("projection");

	let Root = &Temp.Root;

	let _Environment = Root_Environment_Guard::Enabled(Root);

	let mut Expected = LibraryMaintain::Registry::Projection::Rows();

	Expected.sort_by(|Left, Right| Left.Key.cmp(&Right.Key));

	let Store = Store_Path(Root);

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("cold projection publish"),
		true
	);

	let Cold = Last_Stage("Maintain.Registry.Projection");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Published = Store::Derived::Read::Fn(
		&Store,
		Store::Derived::Kind::Enum::GenerationRegistry,
	)
	.expect("published registry rows");

	assert_eq!(Published, Expected);

	let (Identity, Marker) =
		Marker_For(Root, "maintain-registry-projection", "publish")
			.expect("projection marker");

	assert_eq!(
		Marker.Generator,
		format!(
			"Maintain.Registry.Projection@{}",
			Generator::Registry::Generation_Schema
		)
	);

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("warm projection publish"),
		false
	);

	let Warm = Last_Stage("Maintain.Registry.Projection");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::Enum::GenerationRegistry,
		)
		.expect("published registry rows"),
		Expected
	);

	assert_eq!(
		Probe_Why(Root, &Bumped_Generator(&Identity)),
		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why(Root, &Bumped_Configuration(&Identity)),
		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why(Root, &Bumped_Input(&Identity)),
		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Output deletion with the recorded section object intact restores the
	// section and hits without re-publishing.
	std::fs::remove_file(&Store).expect("remove store for restore");

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("restored projection publish"),
		false
	);

	let Restored = Last_Stage("Maintain.Registry.Projection");

	Assert_Stage(&Restored, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::Enum::GenerationRegistry,
		)
		.expect("restored registry rows"),
		Expected
	);

	// Output missing: removing the store and its recorded object misses with
	// Output_Missing and the publish recreates the current rows.
	for Each in &Marker.Outputs {
		Remove_Output_Object(Root, Each);
	}

	std::fs::remove_file(&Store).expect("remove store");

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("output-missing projection publish"),
		true
	);

	let Output_Missing = Last_Stage("Maintain.Registry.Projection");

	Assert_Stage(
		&Output_Missing,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Missing,
		true,
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::Enum::GenerationRegistry,
		)
		.expect("republished registry rows"),
		Expected
	);

	// Output changed with the recorded section object intact: the changed
	// rows are restored from the verified section object and hit.
	let Other = vec![Store::Derived::Row::Type {
		Kind:Store::Derived::Kind::Enum::GenerationRegistry,

		Key:String::from("Header"),

		Values:vec![Store::Derived::Column::Type {
			Name:String::from("Kind"),

			Value:Store::Derived::Value::Enum::Text(String::from("Header")),
		}],

		Provenance:String::from("test"),

		Source_Digest:String::new(),
	}];

	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::Enum::GenerationRegistry,
		&Other,
	)
	.expect("replace registry rows");

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("restored output-changed projection publish"),
		false
	);

	let Restored_Changed = Last_Stage("Maintain.Registry.Projection");

	Assert_Stage(
		&Restored_Changed,
		Cache_Status::Hit,
		Why_Rebuilt::Current,
		false,
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::Enum::GenerationRegistry,
		)
		.expect("restored changed registry rows"),
		Expected
	);

	// Output changed with no recorded object: the stage misses with
	// Output_Changed and republishes the typed rows.
	let (_, Republished) =
		Marker_For(Root, "maintain-registry-projection", "publish")
			.expect("republished projection marker");

	for Each in &Republished.Outputs {
		Remove_Output_Object(Root, Each);
	}

	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::Enum::GenerationRegistry,
		&Other,
	)
	.expect("replace registry rows again");

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("output-changed projection publish"),
		true
	);

	let Output_Changed = Last_Stage("Maintain.Registry.Projection");

	Assert_Stage(
		&Output_Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::Enum::GenerationRegistry,
		)
		.expect("restored registry rows"),
		Expected
	);

	// Cache disabled: the publish still writes the rows, reports
	// Uncached/Cache_Disabled and writes no marker.
	let Disabled = Temp::Create("projection-disabled");

	let _Disabled_Environment =
		Root_Environment_Guard::Disabled(&Disabled.Root);

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(&Disabled.Root)
			.expect("disabled projection publish"),
		true
	);

	let Disabled_Record = Last_Stage("Maintain.Registry.Projection");

	Assert_Stage(
		&Disabled_Record,
		Cache_Status::Uncached,
		Why_Rebuilt::Cache_Disabled,
		true,
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store_Path(&Disabled.Root),
			Store::Derived::Kind::Enum::GenerationRegistry,
		)
		.expect("disabled published rows"),
		Expected
	);

	assert_eq!(
		Marker_Count(&Disabled.Root, "maintain-registry-projection", "publish"),
		0
	);
}

const StateAuthority_Section:&str =
	"Target/Knowledge.redb#DerivedStateAuthority";

fn Prepare_StateAuthority_Root(Root:&Path, Record_Marker:bool) -> Identity {
	for Relative in [
		Codegen::Generator::Services::Constants::ManifestPath::Const,
		"Element/Sky/Source/Function/Sky/Bridge/Function/InstallSkyBridge.ts",
		"Element/Wind/Source/IPC/SkyEvent.ts",
		"Element/Sky/Source/Function/Sky/Bridge/InstallStatusbar.ts",
		"Element/Sky/Source/Function/Sky/Bridge/InstallDiagnostics.ts",
		"Element/Sky/Source/Function/Sky/Bridge/InstallTasksAndDecorations.ts",
		"Element/Sky/Source/Function/Sky/Bridge/InstallProgressTerminalWorkSpace.ts",
		"Element/Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures.ts",
		"Element/Sky/Source/Function/Sky/Bridge/InstallInlineCompletions.ts",
		"Element/Sky/Source/Function/Sky/Bridge/InstallDeadChannelListeners.ts",
	] {
		Write_File(Root, Relative, "// fixture input\n");
	}

	let Store = Store_Path(Root);

	Store::Lifecycle::Event::Write(&Store, &[]).expect("create fact store");

	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::Enum::MainThreadProtocol,
		&[MainThread_Row()],
	)
	.expect("seed MainThreadProtocol rows");

	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::Enum::StateAuthority,
		&[StateAuthority_Row("Authority")],
	)
	.expect("seed StateAuthority rows");

	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<LibraryMaintain::StateAuthority::Domain>(
			&LibraryMaintain::StateAuthority::Input::New(Root),
		)
		.expect("state authority input key");

	let Identity = Identity::New(
		"maintain-state-authority",
		"publish",
		&format!(
			"{}@{}@{}",
			LibraryMaintain::StateAuthority::Domain_ID,
			LibraryMaintain::StateAuthority::Version,
			LibraryMaintain::StateAuthority::Generator
		),
	)
	.With_Input(&Key.0)
	.With_Configuration(
		&Generator::Provenance::Digest::Configuration_Digest(&[
			("stage", "maintain-state-authority-publish"),
			("section", StateAuthority_Section),
		]),
	);

	if Record_Marker {
		let Outputs = Generator::Provenance::Digest::Declared_Outputs(
			Root,
			&[StateAuthority_Section],
		);

		let Digest = Digest_Outputs(&Outputs);

		let Marker =
			Marker::New("Maintain.StateAuthority", &Identity, &Digest, Outputs);

		assert!(Hosted::Stage::Cache::Record(
			&Manager_Of(Root),
			Root,
			&Identity,
			&Marker
		));
	}

	Identity
}

fn MainThread_Row() -> Store::Derived::Row::Type {
	Store::Derived::Row::Type {
		Kind:Store::Derived::Kind::Enum::MainThreadProtocol,

		Key:String::from("Fixture/Method"),

		Values:vec![
			Store::Derived::Column::Type {
				Name:String::from("Owner"),

				Value:Store::Derived::Value::Enum::Text(String::from(
					"StockRenderer",
				)),
			},
			Store::Derived::Column::Type {
				Name:String::from("Method"),

				Value:Store::Derived::Value::Enum::Text(String::from(
					"$fixture",
				)),
			},
		],

		Provenance:String::from("test"),

		Source_Digest:String::new(),
	}
}

fn StateAuthority_Row(Key:&str) -> Store::Derived::Row::Type {
	Store::Derived::Row::Type {
		Kind:Store::Derived::Kind::Enum::StateAuthority,

		Key:Key.to_string(),

		Values:vec![Store::Derived::Column::Type {
			Name:String::from("Authority"),

			Value:Store::Derived::Value::Enum::Text(String::from("Fixture")),
		}],

		Provenance:String::from("test"),

		Source_Digest:String::new(),
	}
}

#[test]
fn StateAuthorityPublishCachesHitAndExplainsChanges() {
	let _Serial = Serial();

	let _Capture = Capture_Guard::Install();

	let Temp = Temp::Create("state-authority");

	let Root = &Temp.Root;

	let _Environment = Root_Environment_Guard::Enabled(Root);

	let Identity = Prepare_StateAuthority_Root(Root, true);

	let Store = Store_Path(Root);

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::StateAuthority::Publish(Root).expect("hit publish"),
		0
	);

	let Hit = Last_Stage("Maintain.StateAuthority");

	Assert_Stage(&Hit, Cache_Status::Hit, Why_Rebuilt::Current, false);

	// The hit returned Ok(0) without deriving: the synthetic seeded section is
	// still what the store holds.
	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,
			Store::Derived::Kind::Enum::StateAuthority,
		)
		.expect("state authority rows"),
		vec![StateAuthority_Row("Authority")]
	);

	let (_, Marker) = Marker_For(Root, "maintain-state-authority", "publish")
		.expect("state authority marker");

	for Each in &Marker.Outputs {
		Remove_Output_Object(Root, Each);
	}

	assert_eq!(
		Probe_Why(Root, &Bumped_Generator(&Identity)),
		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why(Root, &Bumped_Configuration(&Identity)),
		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	// Input change: changing one fingerprinted bridge source changes the
	// derivation key and the marker identity explains Input_Changed.
	Write_File(
		Root,
		"Element/Sky/Source/Function/Sky/Bridge/InstallStatusbar.ts",
		"// changed bridge input\n",
	);

	let Changed_Key = Hosted::Derivation::Machine::New()
		.Key_Of::<LibraryMaintain::StateAuthority::Domain>(
			&LibraryMaintain::StateAuthority::Input::New(Root),
		)
		.expect("changed state authority key");

	assert_ne!(Changed_Key.0, Identity.Input_Digest);

	let mut Changed_Input = Identity.clone();

	Changed_Input.Input_Digest = Changed_Key.0;

	assert_eq!(
		Probe_Why(Root, &Changed_Input),
		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Output changed: replacing the published section rows makes the recorded
	// output stale.
	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::Enum::StateAuthority,
		&[StateAuthority_Row("Other")],
	)
	.expect("change StateAuthority rows");

	assert_eq!(
		Probe_Why(Root, &Identity),
		(Cache_Status::Miss, Why_Rebuilt::Output_Changed)
	);

	// Output missing: removing the store removes the section.
	std::fs::remove_file(&Store).expect("remove store");

	assert_eq!(
		Probe_Why(Root, &Identity),
		(Cache_Status::Miss, Why_Rebuilt::Output_Missing)
	);

	// Cold root: the same identity has no marker and the probe is Miss/Cold.
	let Cold = Temp::Create("state-authority-cold");

	let _Cold_Environment = Root_Environment_Guard::Enabled(&Cold.Root);

	let Cold_Identity = Prepare_StateAuthority_Root(&Cold.Root, false);

	assert_eq!(
		Probe_Why(&Cold.Root, &Cold_Identity),
		(Cache_Status::Miss, Why_Rebuilt::Cold)
	);

	assert_eq!(
		Marker_Count(&Cold.Root, "maintain-state-authority", "publish"),
		0
	);

	// Cache disabled: the probe reports Uncached/Cache_Disabled and the stage
	// never records a marker.
	let Disabled = Temp::Create("state-authority-disabled");

	let _Disabled_Environment =
		Root_Environment_Guard::Disabled(&Disabled.Root);

	let Disabled_Identity = Prepare_StateAuthority_Root(&Disabled.Root, false);

	assert_eq!(
		Probe_Why(&Disabled.Root, &Disabled_Identity),
		(Cache_Status::Uncached, Why_Rebuilt::Cache_Disabled)
	);

	Clear_Captured();

	let Disabled_Outcome =
		LibraryMaintain::StateAuthority::Publish(&Disabled.Root);

	let Disabled_Record = Last_Stage("Maintain.StateAuthority");

	assert_eq!(Disabled_Record.Cache, Cache_Status::Uncached);

	assert_eq!(Disabled_Record.Success, Disabled_Outcome.is_ok());

	assert_eq!(
		Marker_Count(&Disabled.Root, "maintain-state-authority", "publish"),
		0
	);
}

#[test]
fn ImplementationRowsPublishCachesHitAndRejectsDisabledCache() {
	let _Serial = Serial();

	let _Capture = Capture_Guard::Install();

	let Temp = Temp::Create("implementation");

	let Root = &Temp.Root;

	let _Environment = Root_Environment_Guard::Enabled(Root);

	let Store = Store_Path(Root);

	Store::Lifecycle::Event::Write(&Store, &[]).expect("create fact store");

	Store::Derived::Replace::Fn(
		&Store,
		Store::Derived::Kind::Enum::ImplementationState,
		&[Implementation_Row()],
	)
	.expect("seed implementation output");

	let Identity = Implementation::Declared::Identity(Root, &[])
		.expect("implementation identity");

	let Outputs = Generator::Provenance::Digest::Declared_Outputs(
		Root,
		&[Implementation::Declared::Output],
	);

	let Marker = Marker::New(
		Implementation::Declared::Stage,
		&Identity,
		&Digest_Outputs(&Outputs),
		Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager_Of(Root),
		Root,
		&Identity,
		&Marker
	));

	Clear_Captured();

	assert_eq!(
		Implementation::Derive::Rows::Publish(Root, &[]).expect("hit publish"),
		0
	);

	let Hit = Last_Stage(Implementation::Declared::Stage);

	Assert_Stage(&Hit, Cache_Status::Hit, Why_Rebuilt::Current, false);

	let (Marker_Identity, Recorded) = Marker_For(
		Root,
		Implementation::Declared::Namespace,
		Implementation::Declared::Name,
	)
	.expect("implementation marker");

	assert_eq!(
		Recorded.Generator,
		Implementation::Declared::Generator().expect("generator")
	);

	assert_eq!(
		Probe_Why(Root, &Bumped_Generator(&Marker_Identity)),
		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why(Root, &Bumped_Configuration(&Marker_Identity)),
		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why(Root, &Bumped_Input(&Marker_Identity)),
		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Cache disabled: the probe reports Uncached/Cache_Disabled, the stage
	// runs its body (the synthetic root then fails derivation) instead of
	// accepting the hit, and the recorded marker is left untouched.
	{
		let _Disabled = Environment_Guard::Disable_Cache();

		Clear_Captured();

		assert!(Implementation::Derive::Rows::Publish(Root, &[]).is_err());

		let Disabled = Last_Stage(Implementation::Declared::Stage);

		assert_eq!(Disabled.Cache, Cache_Status::Uncached);

		assert!(!Disabled.Success);
	}

	let (After, _) = Marker_For(
		Root,
		Implementation::Declared::Namespace,
		Implementation::Declared::Name,
	)
	.expect("marker after disabled run");

	assert_eq!(After, Marker_Identity);

	// A fresh root with the cache disabled never records a marker.
	let Fresh = Temp::Create("implementation-disabled");

	let _Fresh_Environment = Root_Environment_Guard::Disabled(&Fresh.Root);

	Store::Lifecycle::Event::Write(&Store_Path(&Fresh.Root), &[])
		.expect("create fresh fact store");

	assert!(Implementation::Derive::Rows::Publish(&Fresh.Root, &[]).is_err());

	assert_eq!(
		Marker_Count(
			&Fresh.Root,
			Implementation::Declared::Namespace,
			Implementation::Declared::Name
		),
		0
	);
}

fn Implementation_Row() -> Store::Derived::Row::Type {
	Store::Derived::Row::Type {
		Kind:Store::Derived::Kind::Enum::ImplementationState,

		Key:String::from("Meta/Schema"),

		Values:vec![Store::Derived::Column::Type {
			Name:String::from("Section"),

			Value:Store::Derived::Value::Enum::Text(String::from("Meta")),
		}],

		Provenance:String::from(
			"Maintain.Derive.Implementation@Land.ImplementationState/1",
		),

		Source_Digest:String::new(),
	}
}

fn Repo_Root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn Copy_File(From:&Path, To:&Path) {
	if let Some(Parent) = To.parent() {
		std::fs::create_dir_all(Parent).expect("create copy directory");
	}

	std::fs::copy(From, To).unwrap_or_else(|Why| {
		panic!("copy {} -> {}: {Why}", From.display(), To.display())
	});
}

fn Copy_Directory(From:&Path, To:&Path) {
	std::fs::create_dir_all(To).expect("create copy directory");

	for Entry in std::fs::read_dir(From).expect("read source directory") {
		let Entry = Entry.expect("directory entry");

		let Target = To.join(Entry.file_name());

		if Entry.path().is_dir() {
			Copy_Directory(&Entry.path(), &Target);
		} else {
			Copy_File(&Entry.path(), &Target);
		}
	}
}

fn Prepare_Manual_Root(Root:&Path) {
	let Repo = Repo_Root();

	Copy_File(
		&Repo.join(".config/land/profiles.toml"),
		&Root.join(".config/land/profiles.toml"),
	);

	Copy_File(
		&Repo.join(".vscode/land-config.json"),
		&Root.join(".vscode/land-config.json"),
	);

	for Entry in std::fs::read_dir(&Repo).expect("read repository root") {
		let Entry = Entry.expect("root entry");

		let Name = Entry.file_name().to_string_lossy().to_string();

		if Name.starts_with(".env.Land") && Entry.path().is_file() {
			Copy_File(&Entry.path(), &Root.join(&Name));
		}
	}

	Copy_Directory(
		&Repo.join("Element/Common/Configuration/Source/Domain/Route"),
		&Root.join("Element/Common/Configuration/Source/Domain/Route"),
	);

	Copy_Directory(
		&Repo.join("Element/Maintain/Configuration/Source/Manual/Text"),
		&Root.join("Element/Maintain/Configuration/Source/Manual/Text"),
	);

	Copy_File(
		&Repo.join("Element/Mountain/app-icon.svg"),
		&Root.join("Element/Mountain/app-icon.svg"),
	);

	Copy_File(
		&Repo.join("Element/Mountain/app-icon-reactor.svg"),
		&Root.join("Element/Mountain/app-icon-reactor.svg"),
	);

	Copy_File(
		&Repo.join("Element/Rest/Cargo.toml"),
		&Root.join("Element/Rest/Cargo.toml"),
	);
}

fn Manual_Stage(Record:&Record) {
	assert_eq!(Record.Stage, "Maintain.Manual");
}

#[test]
fn ManualRunCachesColdWarmAndExplainsChanges() {
	let _Serial = Serial();

	let _Capture = Capture_Guard::Install();

	let Temp = Temp::Create("manual");

	let Root = &Temp.Root;

	let _Environment = Root_Environment_Guard::Enabled(Root);

	Prepare_Manual_Root(Root);

	let Readme = Root.join("Documentation/Manual/README.md");

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("cold manual"),
		true
	);

	let Cold = Last_Stage("Maintain.Manual");

	Manual_Stage(&Cold);

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Page = std::fs::read(&Readme).expect("manual readme written");

	assert!(!Page.is_empty());

	let Modified_At = Modified(&Readme);

	let (Identity, Marker) =
		Marker_For(Root, "maintain-manual", "render").expect("manual marker");

	assert_eq!(
		Marker.Generator,
		concat!("Maintain.Manual@", env!("CARGO_PKG_VERSION"))
	);

	assert_eq!(Marker.Outputs.len(), 1);

	assert_eq!(Marker.Outputs[0].At, "Documentation/Manual");

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("warm manual"),
		false
	);

	let Warm = Last_Stage("Maintain.Manual");

	Manual_Stage(&Warm);

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(Modified(&Readme), Modified_At, "warm manual rewrote a page");

	assert_eq!(std::fs::read(&Readme).expect("manual readme"), Page);

	assert_eq!(
		Probe_Why(Root, &Bumped_Generator(&Identity)),
		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why(Root, &Bumped_Configuration(&Identity)),
		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why(Root, &Bumped_Input(&Identity)),
		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Output deletion with the verified tree manifest and child objects intact
	// restores the whole manual tree and hits without rendering.
	std::fs::remove_dir_all(Root.join("Documentation/Manual"))
		.expect("remove manual tree for restore");

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("restored manual"),
		false
	);

	let Restored = Last_Stage("Maintain.Manual");

	Manual_Stage(&Restored);

	Assert_Stage(&Restored, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(std::fs::read(&Readme).expect("manual readme restored"), Page);

	// Output deletion with no recorded tree manifest misses with Output_Missing
	// and the writing run recreates the tree.
	for Each in &Marker.Outputs {
		Remove_Output_Object(Root, Each);
	}

	std::fs::remove_dir_all(Root.join("Documentation/Manual"))
		.expect("remove manual tree");

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("output-missing manual"),
		true
	);

	let Output_Missing = Last_Stage("Maintain.Manual");

	Manual_Stage(&Output_Missing);

	Assert_Stage(
		&Output_Missing,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Missing,
		true,
	);

	assert_eq!(std::fs::read(&Readme).expect("manual readme restored"), Page);

	// Output byte change with the verified tree manifest intact: the changed
	// page is restored from the child object and the stage hits.
	let (_, Restored_Marker) = Marker_For(Root, "maintain-manual", "render")
		.expect("restored manual marker");

	std::fs::write(&Readme, b"tampered manual\n").expect("tamper manual page");

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("restored output-changed manual"),
		false
	);

	let Restored_Changed = Last_Stage("Maintain.Manual");

	Manual_Stage(&Restored_Changed);

	Assert_Stage(
		&Restored_Changed,
		Cache_Status::Hit,
		Why_Rebuilt::Current,
		false,
	);

	assert_eq!(std::fs::read(&Readme).expect("manual readme restored"), Page);

	// Output byte change with no recorded tree manifest misses with
	// Output_Changed and the writing run restores the generated bytes.
	for Each in &Restored_Marker.Outputs {
		Remove_Output_Object(Root, Each);
	}

	std::fs::write(&Readme, b"tampered manual\n").expect("tamper manual page");

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("output-changed manual"),
		true
	);

	let Output_Changed = Last_Stage("Maintain.Manual");

	Manual_Stage(&Output_Changed);

	Assert_Stage(
		&Output_Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert_eq!(std::fs::read(&Readme).expect("manual readme restored"), Page);

	// Input change: changing a catalog input changes the rendered catalog
	// digest and misses with Input_Changed.
	let Pairings = Root.join(".config/land/profiles.toml");

	let Text = std::fs::read_to_string(&Pairings).expect("read pairings");

	let Mutated = Text.replacen(
		"[pair.debug]\ncargo_profile = \"dev\"",
		"[pair.debug]\ncargo_profile = \"release\"",
		1,
	);

	assert_ne!(Mutated, Text, "pairings fixture changed");

	std::fs::write(&Pairings, &Mutated).expect("write changed pairings");

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("input-changed manual"),
		true
	);

	let Input_Changed = Last_Stage("Maintain.Manual");

	Manual_Stage(&Input_Changed);

	Assert_Stage(
		&Input_Changed,
		Cache_Status::Miss,
		Why_Rebuilt::Input_Changed,
		true,
	);

	// Check and DryRun always render fresh and never consult or write the
	// cache; a fresh root stays without outputs and without a marker.
	let Fresh = Temp::Create("manual-check");

	let _Fresh_Environment = Root_Environment_Guard::Enabled(&Fresh.Root);

	Prepare_Manual_Root(&Fresh.Root);

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(&Fresh.Root, false, true)
			.expect("check manual"),
		true
	);

	let Check = Last_Stage("Maintain.Manual");

	Manual_Stage(&Check);

	Assert_Stage(
		&Check,
		Cache_Status::Uncached,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert!(!Fresh.Root.join("Documentation/Manual").exists());

	assert_eq!(Marker_Count(&Fresh.Root, "maintain-manual", "render"), 0);

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(&Fresh.Root, true, false)
			.expect("dry-run manual"),
		true
	);

	let DryRun = Last_Stage("Maintain.Manual");

	Manual_Stage(&DryRun);

	Assert_Stage(
		&DryRun,
		Cache_Status::Uncached,
		Why_Rebuilt::Output_Changed,
		true,
	);

	assert!(!Fresh.Root.join("Documentation/Manual").exists());

	assert_eq!(Marker_Count(&Fresh.Root, "maintain-manual", "render"), 0);

	// Cache disabled: the writing run writes the manual, reports
	// Uncached/Cache_Disabled and records no marker.
	let Disabled = Temp::Create("manual-disabled");

	let _Disabled_Environment =
		Root_Environment_Guard::Disabled(&Disabled.Root);

	Prepare_Manual_Root(&Disabled.Root);

	Clear_Captured();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(&Disabled.Root, false, false)
			.expect("disabled manual"),
		true
	);

	let Disabled_Record = Last_Stage("Maintain.Manual");

	Manual_Stage(&Disabled_Record);

	Assert_Stage(
		&Disabled_Record,
		Cache_Status::Uncached,
		Why_Rebuilt::Cache_Disabled,
		true,
	);

	assert!(Disabled.Root.join("Documentation/Manual/README.md").is_file());

	assert_eq!(Marker_Count(&Disabled.Root, "maintain-manual", "render"), 0);
}
