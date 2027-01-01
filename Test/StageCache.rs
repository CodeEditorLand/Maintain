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
//! - `Codegen::Engine::Run::Fn` per-file and stale matrix: tampering one output
//!   and dropping its object rewrites only that output while sibling mtimes
//!   stay unchanged; deleting one output and its object restores only that
//!   output; a previous marker with an extra plain-file output deletes the
//!   stale file on a real run (`Changed=true`, new marker records only declared
//!   outputs), while a dry run reports it without deleting or recording.
//! - `Codegen::Engine::All::Plan::Waves`: the wave plan is deterministic,
//!   covers every `Operations::Const` entry once, and keeps conflicting verbs
//!   in separate waves.
//! - `Codegen::Engine::Run::Fn` per-verb batch matrix (`Endpoint` stamped and
//!   `DiagnosticRegistry` verbatim): cold misses write every output, warm hits
//!   rewrite nothing, tampering one output and dropping its object rewrites
//!   only that output while sibling mtimes stay unchanged, and deleting one
//!   output and its object restores only that output.
//! - `Codegen::Engine::Run::Fn` single-output matrix (`PathLayout` and
//!   `EnvironmentDescriptor`, both on shared `Emit::Skip::Verbatim`): cold
//!   writes, warm hits without rewriting, tampering plus object removal misses
//!   `Output_Changed`, and deleting plus object removal misses
//!   `Output_Missing`; both restore the original bytes.
//! - `Codegen::Engine::Run::Fn` remaining batch verbs: `TerminalRegistry`
//!   (`Output::Batch::Bytes`) and `EnvironmentRegistry`
//!   (`Output::Batch::Verbatim` with directory `Output::Prune`)
//!   cold/warm/tamper/delete with sibling-mtime checks; the EnvironmentRegistry
//!   miss prunes a stale file under its generated directory while restoring the
//!   changed sibling.
//! - `Codegen::Engine::Run::Fn` `Tier` (`Output::Batch::Bytes_Emits`, single
//!   Wind mirror) and `URISchemeRegistry` (`Output::Batch::Bytes`, three
//!   outputs): cold/warm/tamper/delete with sibling-mtime checks on the batch
//!   verb; both restore original bytes.
//! - `Derivation::Catalog` `Emit_One`/`Check_One` on the registered
//!   zero-artifact `tools.build-config` domain: the cold emit is `Miss`/`Cold`
//!   and records the verified `derivation:tools.build-config#Output` identity
//!   row, the warm emit and check are `Hit`/`Current`, a changed declared input
//!   is `Miss`/`Input_Changed`, the recorded marker identity explains
//!   `Generator_Changed`, `Configuration_Changed` and `Input_Changed`, and a
//!   disabled cache reports `Uncached`/`Cache_Disabled` for both emit and check
//!   and writes no marker. The artifact-bearing scratch-domain
//!   `Emit_Domain`/`Check_Domain` matrix lives in the owning module's unit
//!   tests (`Configuration/Source/Derivation/Catalog.rs`).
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
//! - `Provenance::Run::Fn(Root, false)`: the writing run misses cold with
//!   `Changed=true`, records the `maintain-provenance`/`write` marker with the
//!   `DerivedProvenanceLedger` and `DerivedGenerationRegistry` section rows,
//!   the second run hits with `Changed=false` and does not rewrite the store;
//!   the marker identity explains `Generator_Changed`, `Configuration_Changed`
//!   and `Input_Changed`; editing a declared ledger input misses with
//!   `Input_Changed`; removing the store misses with `Output_Missing`; a
//!   disabled cache reports `Uncached`/`Cache_Disabled` and writes no marker.
//!   `--Check` stays always-run and consults no stage marker.
//! - `Gate::Stage::Run`: the outcome codec round-trips length fields, tabs and
//!   newlines; a cold run misses with `Cold`, records the `gate:<Name>#Outcome`
//!   outcome section and its content-addressed object; the warm run hits
//!   without running the body; input and configuration changes miss with
//!   `Input_Changed` and `Configuration_Changed`; removing the outcome object
//!   misses with `Output_Missing`; failed outcomes are never recorded; a
//!   disabled cache reports `Uncached`/`Cache_Disabled` and writes no marker.
//! - `Manual::Run::Fn`: the writing run misses cold and writes the manual tree,
//!   the second run hits and rewrites nothing; `Check`/`DryRun` always render
//!   without consulting or writing the cache; removing the manual tree misses
//!   with `Output_Missing`; editing a generated page misses with
//!   `Output_Changed`; editing a catalog input misses with `Input_Changed`; a
//!   disabled cache reports `Uncached`/`Cache_Disabled` and writes no marker.
//! - `Manual::Run::Fn` per-page incremental: cold writes every page and records
//!   one `maintain-manual`/`page/<At>` marker per output; a pairings input
//!   change rewrites only the changed profile and index pages while unrelated
//!   pages keep their bytes and mtimes; a template edit invalidates its page
//!   and the whole-tree input; deleting a page with the whole-tree marker
//!   evicted repairs only that page through its per-page slot; the incremental
//!   tree digest equals a fresh cold tree.
//! - `Template::Profiles::Project::Fn`: cold writes every profile config,
//!   pairing manifest, alias table and descriptor table with per-output
//!   `maintain-template` markers; a warm run is unchanged; a pairings input
//!   change rewrites only the affected profile and aggregate files; a deleted
//!   profile file is restored; a disabled cache writes no marker; the
//!   incremental generated tree equals a fresh cold tree.
//! - `Template::NPMrc::Write::Fn`, `Template::CargoConfig::Project::Write::Fn`
//!   and `Template::TsconfigCheck::Write::Fn`: cold write, warm hit, deleted
//!   output repair and tsconfig tamper repair through their output slots.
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

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};

use Hosted::Stage::{
	Cache::{Digest_Outputs, Identity, Manager_Of, Marker, Output},
	Cache_Status,
	Record,
	Why_Rebuilt,
};

fn Scratch_Temp(Label: &str) -> TestSupport::Scratch::Temp::Guard {
	static NEXT: AtomicUsize = AtomicUsize::new(0);

	let Temp = TestSupport::Scratch::Temp::Fn(
		"land-maintain-stage-cache",
		&format!("{Label}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
	);

	std::fs::create_dir_all(Temp.Root.join("Target"))
		.expect("create temporary root");

	Temp
}

fn Store_Path(Root: &Path) -> PathBuf { Root.join("Target/Knowledge.redb") }

fn Modified(At: &Path) -> std::time::SystemTime {
	std::fs::metadata(At)
		.and_then(|Each| Each.modified())
		.expect("file metadata")
}

fn Assert_Stage(
	Record: &Record,
	Cache: Cache_Status,
	Why: Why_Rebuilt,
	Changed: bool,
) {
	assert_eq!(Record.Cache, Cache, "stage {}", Record.Stage);

	assert_eq!(Record.Why_Rebuilt, Why, "stage {}", Record.Stage);

	assert_eq!(Record.Changed, Changed, "stage {}", Record.Stage);

	assert!(Record.Success, "stage {} failed", Record.Stage);
}

fn Object_Of(Root: &Path, Digest: &str) -> PathBuf {
	Manager_Of(Root).Root().join("objects").join(Digest)
}

fn Remove_Output_Object(Root: &Path, Output: &Output) {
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

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Codegen::Engine::Verb::EngineVerbEnum::DirectoryFence;

	let Outputs = [
		"Element/Maintain/Configuration/Source/Gate/Shell/Skip.rs",

		"Element/Maintain/RunWatcher/Source/Skip.rs",

		"Element/Exchange/Configuration/Source/Atlas/Skip.rs",
	];

	let Input_Path =
		"Element/Maintain/Runtime/Source/Runtime/Walk/Skip/Build.rs";

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold codegen run"),

		true
	);

	let Cold = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Original: Vec<(PathBuf, Vec<u8>)> = Outputs
		.iter()
		.map(|Relative| {
			let At = Root.join(Relative);

			let Bytes = std::fs::read(&At).expect("declared output written");

			assert!(!Bytes.is_empty());

			(At, Bytes)
		})
		.collect();

	let (Identity, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("codegen marker");

	assert_eq!(Marker.Generator, "Maintain.Codegen.DirectoryFence@1.0.0");

	assert_eq!(Marker.Outputs.len(), Outputs.len());

	assert!(Marker.Matches(&Identity));

	let Before: Vec<std::time::SystemTime> =
		Original.iter().map(|(At, _)| Modified(At)).collect();

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm codegen run"),

		false
	);

	let Warm = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	for (Index, (At, Bytes)) in Original.iter().enumerate() {
		assert_eq!(std::fs::read(At).expect("output readable"), *Bytes);

		assert_eq!(Modified(At), Before[Index], "warm run rewrote output");
	}

	// Input change: the declared input digest changes and the stage misses
	// with Input_Changed; the body reruns but its pre-render cache keeps the
	// output bytes and mtime unchanged.
	Scratch::Write::Fn(Root, Input_Path, "// changed declared input\n");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("input-changed codegen run"),

		false
	);

	let Input_Changed = Capture::Last::Fn("Codegen.DirectoryFence");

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
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("updated codegen marker");

	// Configuration change: a DryRun probe changes the dry-run configuration
	// digest while inputs and generator stay the same.
	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, true)
			.expect("dry-run codegen run"),

		false
	);

	let Configuration_Changed = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(
		&Configuration_Changed,

		Cache_Status::Miss,

		Why_Rebuilt::Configuration_Changed,

		false,
	);

	// A DryRun never records: the write marker is still the one above.
	let (After_Dry, _) =
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("marker after dry run");

	assert_eq!(After_Dry, Identity);

	// Generator/owner version change and the stale-identity reasons on the
	// recorded marker identity.
	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Generator::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Configuration::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Input::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Output deletion with the verified object intact restores the file and
	// hits without running the generator body.
	let First_Output = &Marker.Outputs[0];

	let First_At = Root.join(&First_Output.At);

	std::fs::remove_file(&First_At).expect("delete output");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("restored codegen run"),

		false
	);

	let Restored = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(&Restored, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(
		std::fs::read(&First_At).expect("restored output"),

		Original[0].1
	);

	// Output deletion without its object misses with Output_Missing and the
	// generator rewrites the declared output.
	std::fs::remove_file(&First_At).expect("delete output again");

	Remove_Output_Object(Root, First_Output);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("output-missing codegen run"),

		true
	);

	let Output_Missing = Capture::Last::Fn("Codegen.DirectoryFence");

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

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("output-changed codegen run"),

		true
	);

	let Output_Changed = Capture::Last::Fn("Codegen.DirectoryFence");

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
	let Disabled = Scratch_Temp("codegen-disabled");

	let _Disabled_Environment = Environment::Cache::Fn(&Disabled.Root, false);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(
			&Disabled.Root,

			Operation,

			false
		)
		.expect("disabled codegen run"),

		true
	);

	let Disabled_Record = Capture::Last::Fn("Codegen.DirectoryFence");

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
		Marker_Count::Fn(&Disabled.Root, "maintain-codegen", "DirectoryFence"),

		0
	);

	assert_eq!(
		Marker_Count::Fn(&Disabled.Root, "maintain-codegen-render", Outputs[0]),

		0
	);
}

#[test]
fn RegistryProjectionPublishCachesColdWarmAndOutputChanges() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("projection");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let mut Expected = LibraryMaintain::Registry::Projection::Rows();

	Expected.sort_by(|Left, Right| Left.Key.cmp(&Right.Key));

	let Store = Store_Path(Root);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("cold projection publish"),

		true
	);

	let Cold = Capture::Last::Fn("Maintain.Registry.Projection");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Published = Store::Derived::Read::Fn(
		&Store,

		Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
	)
	.expect("published registry rows");

	assert_eq!(Published, Expected);

	let (Identity, Marker) =
		Marker_For::Fn(Root, "maintain-registry-projection", "publish")
			.expect("projection marker");

	assert_eq!(
		Marker.Generator,

		format!(
			"Maintain.Registry.Projection@{}",

			GeneratorRegistry::Generation_Schema
		)
	);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("warm projection publish"),

		false
	);

	let Warm = Capture::Last::Fn("Maintain.Registry.Projection");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,

			Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
		)
		.expect("published registry rows"),

		Expected
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Generator::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Configuration::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Input::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Output deletion with the recorded section object intact restores the
	// section and hits without re-publishing.
	std::fs::remove_file(&Store).expect("remove store for restore");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("restored projection publish"),

		false
	);

	let Restored = Capture::Last::Fn("Maintain.Registry.Projection");

	Assert_Stage(&Restored, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,

			Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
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

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("output-missing projection publish"),

		true
	);

	let Output_Missing = Capture::Last::Fn("Maintain.Registry.Projection");

	Assert_Stage(
		&Output_Missing,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Missing,

		true,
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,

			Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
		)
		.expect("republished registry rows"),

		Expected
	);

	// Output changed with the recorded section object intact: the changed
	// rows are restored from the verified section object and hit.
	let Other = vec![Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,

		Key: String::from("Header"),

		Values: vec![Store::Derived::Column::DerivedColumn {
			Name: String::from("Kind"),

			Value: Store::Derived::Value::DerivedValueEnum::Text(String::from(
				"Header",
			)),
		}],

		Provenance: String::from("test"),

		Source_Digest: String::new(),
	}];

	Store::Derived::Replace::Fn(
		&Store,

		Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,

		&Other,
	)
	.expect("replace registry rows");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("restored output-changed projection publish"),

		false
	);

	let Restored_Changed = Capture::Last::Fn("Maintain.Registry.Projection");

	Assert_Stage(
		&Restored_Changed,

		Cache_Status::Hit,

		Why_Rebuilt::Current,

		false,
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,

			Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
		)
		.expect("restored changed registry rows"),

		Expected
	);

	// Output changed with no recorded object: the stage misses with
	// Output_Changed and republishes the typed rows.
	let (_, Republished) =
		Marker_For::Fn(Root, "maintain-registry-projection", "publish")
			.expect("republished projection marker");

	for Each in &Republished.Outputs {
		Remove_Output_Object(Root, Each);
	}

	Store::Derived::Replace::Fn(
		&Store,

		Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,

		&Other,
	)
	.expect("replace registry rows again");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(Root)
			.expect("output-changed projection publish"),

		true
	);

	let Output_Changed = Capture::Last::Fn("Maintain.Registry.Projection");

	Assert_Stage(
		&Output_Changed,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Changed,

		true,
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,

			Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
		)
		.expect("restored registry rows"),

		Expected
	);

	// Cache disabled: the publish still writes the rows, reports
	// Uncached/Cache_Disabled and writes no marker.
	let Disabled = Scratch_Temp("projection-disabled");

	let _Disabled_Environment = Environment::Cache::Fn(&Disabled.Root, false);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Registry::Projection::Publish(&Disabled.Root)
			.expect("disabled projection publish"),

		true
	);

	let Disabled_Record = Capture::Last::Fn("Maintain.Registry.Projection");

	Assert_Stage(
		&Disabled_Record,

		Cache_Status::Uncached,

		Why_Rebuilt::Cache_Disabled,

		true,
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Store_Path(&Disabled.Root),

			Store::Derived::Kind::DerivedKindEnum::GenerationRegistry,
		)
		.expect("disabled published rows"),

		Expected
	);

	assert_eq!(
		Marker_Count::Fn(
			&Disabled.Root,

			"maintain-registry-projection",

			"publish"
		),

		0
	);
}

const StateAuthority_Section: &str =
	"Target/Knowledge.redb#DerivedStateAuthority";

fn Prepare_StateAuthority_Root(Root: &Path, Record_Marker: bool) -> Identity {

	for &Relative in ::StateAuthority::Inputs {
		Scratch::Write::Fn(Root, Relative, "// fixture input\n");
	}

	let Store = Store_Path(Root);

	Store::Lifecycle::Event::Write(&Store, &[]).expect("create fact store");

	Store::Derived::Replace::Fn(
		&Store,

		Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol,

		&[MainThread_Row()],
	)
	.expect("seed MainThreadProtocol rows");

	Store::Derived::Replace::Fn(
		&Store,

		Store::Derived::Kind::DerivedKindEnum::StateAuthority,

		&[StateAuthority_Row("Authority")],
	)
	.expect("seed StateAuthority rows");

	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<::StateAuthority::Domain>(&::StateAuthority::Input::New(Root))
		.expect("state authority input key");

	let Identity = Identity::New(
		"maintain-state-authority",

		"publish",

		&format!(
			"{}@{}@{}",

			::StateAuthority::Domain_ID,

			::StateAuthority::Version,

			::StateAuthority::Generator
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

fn MainThread_Row() -> Store::Derived::Row::DerivedRowType {

	Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol,

		Key: String::from("Fixture/Method"),

		Values: vec![
			Store::Derived::Column::DerivedColumn {
				Name: String::from("Owner"),

				Value: Store::Derived::Value::DerivedValueEnum::Text(
					String::from("StockRenderer"),
				),
			},

			Store::Derived::Column::DerivedColumn {
				Name: String::from("Method"),

				Value: Store::Derived::Value::DerivedValueEnum::Text(
					String::from("$fixture"),
				),
			},
		],

		Provenance: String::from("test"),

		Source_Digest: String::new(),
	}
}

fn StateAuthority_Row(Key: &str) -> Store::Derived::Row::DerivedRowType {

	Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::StateAuthority,

		Key: Key.to_string(),

		Values: vec![Store::Derived::Column::DerivedColumn {
			Name: String::from("Authority"),

			Value: Store::Derived::Value::DerivedValueEnum::Text(String::from(
				"Fixture",
			)),
		}],

		Provenance: String::from("test"),

		Source_Digest: String::new(),
	}
}

#[test]
fn StateAuthorityPublishCachesHitAndExplainsChanges() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("state-authority");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Identity = Prepare_StateAuthority_Root(Root, true);

	let Store = Store_Path(Root);

	Capture::Clear::Fn();

	assert_eq!(::StateAuthority::Publish(Root).expect("hit publish"), 0);

	let Hit = Capture::Last::Fn("Maintain.StateAuthority");

	Assert_Stage(&Hit, Cache_Status::Hit, Why_Rebuilt::Current, false);

	// The hit returned Ok(0) without deriving: the synthetic seeded section is
	// still what the store holds.
	assert_eq!(
		Store::Derived::Read::Fn(
			&Store,

			Store::Derived::Kind::DerivedKindEnum::StateAuthority,
		)
		.expect("state authority rows"),

		vec![StateAuthority_Row("Authority")]
	);

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-state-authority", "publish")
			.expect("state authority marker");

	for Each in &Marker.Outputs {
		Remove_Output_Object(Root, Each);
	}

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Generator::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Configuration::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	// Input change: changing one fingerprinted bridge source changes the
	// derivation key and the marker identity explains Input_Changed.
	Scratch::Write::Fn(
		Root,

		"Element/Sky/Source/Function/Sky/Bridge/InstallStatusbar.ts",

		"// changed bridge input\n",
	);

	let Changed_Key = Hosted::Derivation::Machine::New()
		.Key_Of::<::StateAuthority::Domain>(&::StateAuthority::Input::New(Root))
		.expect("changed state authority key");

	assert_ne!(Changed_Key.0, Identity.Input_Digest);

	let mut Changed_Input = Identity.clone();

	Changed_Input.Input_Digest = Changed_Key.0;

	assert_eq!(
		Probe_Why::Fn(Root, &Changed_Input, |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Output changed: replacing the published section rows makes the recorded
	// output stale.
	Store::Derived::Replace::Fn(
		&Store,

		Store::Derived::Kind::DerivedKindEnum::StateAuthority,

		&[StateAuthority_Row("Other")],
	)
	.expect("change StateAuthority rows");

	assert_eq!(
		Probe_Why::Fn(Root, &Identity, |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Output_Changed)
	);

	// Output missing: removing the store removes the section.
	std::fs::remove_file(&Store).expect("remove store");

	assert_eq!(
		Probe_Why::Fn(Root, &Identity, |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Output_Missing)
	);

	// Cold root: the same identity has no marker and the probe is Miss/Cold.
	let Cold = Scratch_Temp("state-authority-cold");

	let _Cold_Environment = Environment::Cache::Fn(&Cold.Root, true);

	let Cold_Identity = Prepare_StateAuthority_Root(&Cold.Root, false);

	assert_eq!(
		Probe_Why::Fn(&Cold.Root, &Cold_Identity, |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				&Cold.Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Cold)
	);

	assert_eq!(
		Marker_Count::Fn(&Cold.Root, "maintain-state-authority", "publish"),

		0
	);

	// Cache disabled: the probe reports Uncached/Cache_Disabled and the stage
	// never records a marker.
	let Disabled = Scratch_Temp("state-authority-disabled");

	let _Disabled_Environment = Environment::Cache::Fn(&Disabled.Root, false);

	let Disabled_Identity = Prepare_StateAuthority_Root(&Disabled.Root, false);

	assert_eq!(
		Probe_Why::Fn(&Disabled.Root, &Disabled_Identity, |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				&Disabled.Root,

				Outputs,
			)
		}),

		(Cache_Status::Uncached, Why_Rebuilt::Cache_Disabled)
	);

	Capture::Clear::Fn();

	let Disabled_Outcome = ::StateAuthority::Publish(&Disabled.Root);

	let Disabled_Record = Capture::Last::Fn("Maintain.StateAuthority");

	assert_eq!(Disabled_Record.Cache, Cache_Status::Uncached);

	assert_eq!(Disabled_Record.Success, Disabled_Outcome.is_ok());

	assert_eq!(
		Marker_Count::Fn(&Disabled.Root, "maintain-state-authority", "publish"),

		0
	);
}

#[test]
fn ImplementationRowsPublishCachesHitAndRejectsDisabledCache() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("implementation");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Store = Store_Path(Root);

	Store::Lifecycle::Event::Write(&Store, &[]).expect("create fact store");

	Store::Derived::Replace::Fn(
		&Store,

		Store::Derived::Kind::DerivedKindEnum::ImplementationState,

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

	Capture::Clear::Fn();

	assert_eq!(
		Implementation::Derive::Rows::Publish(Root, &[]).expect("hit publish"),

		0
	);

	let Hit = Capture::Last::Fn(Implementation::Declared::Stage);

	Assert_Stage(&Hit, Cache_Status::Hit, Why_Rebuilt::Current, false);

	let (Marker_Identity, Recorded) = Marker_For::Fn(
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
		Probe_Why::Fn(
			Root,

			&Bumped_Generator::Fn(&Marker_Identity),

			|Outputs| {
				Generator::Provenance::Digest::Declared_Outputs_Current(
					Root, Outputs,
				)
			}
		),

		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(
			Root,

			&Bumped_Configuration::Fn(&Marker_Identity),

			|Outputs| {
				Generator::Provenance::Digest::Declared_Outputs_Current(
					Root, Outputs,
				)
			}
		),

		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Input::Fn(&Marker_Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Cache disabled: the probe reports Uncached/Cache_Disabled, the stage
	// runs its body (the synthetic root then fails derivation) instead of
	// accepting the hit, and the recorded marker is left untouched.
	{
		let _Disabled = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("0"));

		Capture::Clear::Fn();

		assert!(Implementation::Derive::Rows::Publish(Root, &[]).is_err());

		let Disabled = Capture::Last::Fn(Implementation::Declared::Stage);

		assert_eq!(Disabled.Cache, Cache_Status::Uncached);

		assert!(!Disabled.Success);
	}

	let (After, _) = Marker_For::Fn(
		Root,

		Implementation::Declared::Namespace,

		Implementation::Declared::Name,
	)
	.expect("marker after disabled run");

	assert_eq!(After, Marker_Identity);

	// A fresh root with the cache disabled never records a marker.
	let Fresh = Scratch_Temp("implementation-disabled");

	let _Fresh_Environment = Environment::Cache::Fn(&Fresh.Root, false);

	Store::Lifecycle::Event::Write(&Store_Path(&Fresh.Root), &[])
		.expect("create fresh fact store");

	assert!(Implementation::Derive::Rows::Publish(&Fresh.Root, &[]).is_err());

	assert_eq!(
		Marker_Count::Fn(
			&Fresh.Root,

			Implementation::Declared::Namespace,

			Implementation::Declared::Name
		),

		0
	);
}

fn Implementation_Row() -> Store::Derived::Row::DerivedRowType {

	Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::ImplementationState,

		Key: String::from("Meta/Schema"),

		Values: vec![Store::Derived::Column::DerivedColumn {
			Name: String::from("Section"),

			Value: Store::Derived::Value::DerivedValueEnum::Text(String::from(
				"Meta",
			)),
		}],

		Provenance: String::from(
			"Maintain.Derive.Implementation@Land.ImplementationState/1",
		),

		Source_Digest: String::new(),
	}
}

fn Repo_Root() -> PathBuf {

	Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn Copy_File(From: &Path, To: &Path) {

	if let Some(Parent) = To.parent() {
		std::fs::create_dir_all(Parent).expect("create copy directory");
	}

	std::fs::copy(From, To).unwrap_or_else(|Why| {
		panic!("copy {} -> {}: {Why}", From.display(), To.display())
	});
}

fn Copy_Directory(From: &Path, To: &Path) {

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

fn Prepare_Manual_Root(Root: &Path) {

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
		&Repo.join("Element/Maintain/Manual/Source/Text"),

		&Root.join("Element/Maintain/Manual/Source/Text"),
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

fn Manual_Stage(Record: &Record) {

	assert_eq!(Record.Stage, "Maintain.Manual");
}

#[test]
fn ManualRunCachesColdWarmAndExplainsChanges() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("manual");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	Prepare_Manual_Root(Root);

	let Readme = Root.join("Documentation/Manual/README.md");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("cold manual"),

		true
	);

	let Cold = Capture::Last::Fn("Maintain.Manual");

	Manual_Stage(&Cold);

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Page = std::fs::read(&Readme).expect("manual readme written");

	assert!(!Page.is_empty());

	let Modified_At = Modified(&Readme);

	let (Identity, Marker) = Marker_For::Fn(Root, "maintain-manual", "render")
		.expect("manual marker");

	assert_eq!(Marker.Generator, ::Manual::Run::Generator);

	assert_eq!(Marker.Outputs.len(), 1);

	assert_eq!(Marker.Outputs[0].At, "Documentation/Manual");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("warm manual"),

		false
	);

	let Warm = Capture::Last::Fn("Maintain.Manual");

	Manual_Stage(&Warm);

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(Modified(&Readme), Modified_At, "warm manual rewrote a page");

	assert_eq!(std::fs::read(&Readme).expect("manual readme"), Page);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Generator::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Configuration::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Input::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Output deletion with the verified tree manifest and child objects intact
	// restores the whole manual tree and hits without rendering.
	std::fs::remove_dir_all(Root.join("Documentation/Manual"))
		.expect("remove manual tree for restore");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("restored manual"),

		false
	);

	let Restored = Capture::Last::Fn("Maintain.Manual");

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

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("output-missing manual"),

		true
	);

	let Output_Missing = Capture::Last::Fn("Maintain.Manual");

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
	let (_, Restored_Marker) =
		Marker_For::Fn(Root, "maintain-manual", "render")
			.expect("restored manual marker");

	std::fs::write(&Readme, b"tampered manual\n").expect("tamper manual page");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("restored output-changed manual"),

		false
	);

	let Restored_Changed = Capture::Last::Fn("Maintain.Manual");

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

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("output-changed manual"),

		true
	);

	let Output_Changed = Capture::Last::Fn("Maintain.Manual");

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

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("input-changed manual"),

		true
	);

	let Input_Changed = Capture::Last::Fn("Maintain.Manual");

	Manual_Stage(&Input_Changed);

	Assert_Stage(
		&Input_Changed,

		Cache_Status::Miss,

		Why_Rebuilt::Input_Changed,

		true,
	);

	// Check and DryRun always render fresh and never consult or write the
	// cache; a fresh root stays without outputs and without a marker.
	let Fresh = Scratch_Temp("manual-check");

	let _Fresh_Environment = Environment::Cache::Fn(&Fresh.Root, true);

	Prepare_Manual_Root(&Fresh.Root);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(&Fresh.Root, false, true)
			.expect("check manual"),

		true
	);

	let Check = Capture::Last::Fn("Maintain.Manual");

	Manual_Stage(&Check);

	Assert_Stage(
		&Check,

		Cache_Status::Uncached,

		Why_Rebuilt::Output_Changed,

		true,
	);

	assert!(!Fresh.Root.join("Documentation/Manual").exists());

	assert_eq!(Marker_Count::Fn(&Fresh.Root, "maintain-manual", "render"), 0);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(&Fresh.Root, true, false)
			.expect("dry-run manual"),

		true
	);

	let DryRun = Capture::Last::Fn("Maintain.Manual");

	Manual_Stage(&DryRun);

	Assert_Stage(
		&DryRun,

		Cache_Status::Uncached,

		Why_Rebuilt::Output_Changed,

		true,
	);

	assert!(!Fresh.Root.join("Documentation/Manual").exists());

	assert_eq!(Marker_Count::Fn(&Fresh.Root, "maintain-manual", "render"), 0);

	// Cache disabled: the writing run writes the manual, reports
	// Uncached/Cache_Disabled and records no marker.
	let Disabled = Scratch_Temp("manual-disabled");

	let _Disabled_Environment = Environment::Cache::Fn(&Disabled.Root, false);

	Prepare_Manual_Root(&Disabled.Root);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(&Disabled.Root, false, false)
			.expect("disabled manual"),

		true
	);

	let Disabled_Record = Capture::Last::Fn("Maintain.Manual");

	Manual_Stage(&Disabled_Record);

	Assert_Stage(
		&Disabled_Record,

		Cache_Status::Uncached,

		Why_Rebuilt::Cache_Disabled,

		true,
	);

	assert!(Disabled.Root.join("Documentation/Manual/README.md").is_file());

	assert_eq!(
		Marker_Count::Fn(&Disabled.Root, "maintain-manual", "render"),

		0
	);
}

fn Evict_Marker(Root: &Path, Namespace: &str, Name: &str) {

	let Some((Identity, _)) = Marker_For::Fn(Root, Namespace, Name) else {
		return;
	};

	let Ok(Key) = Identity.Key() else {
		return;
	};

	let _ = Manager_Of(Root).Evict(&Key);
}

#[test]
fn ManualRunIsIncrementalPerPageAndEquivalent() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("manual-incremental");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	Prepare_Manual_Root(Root);

	let Readme = Root.join("Documentation/Manual/README.md");

	let Page_Changed = Root.join("Documentation/Manual/Profiles/debug.md");

	let Page_Stable =
		Root.join("Documentation/Manual/Profiles/debug-mountain.md");

	let Json_Page = Root.join("Documentation/Manual/index.json");

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("cold manual"),

		true
	);

	let Stable_Bytes = std::fs::read(&Page_Stable).expect("stable page");

	let Changed_Bytes = std::fs::read(&Page_Changed).expect("changed page");

	let Readme_Bytes = std::fs::read(&Readme).expect("readme");

	let Json_Bytes = std::fs::read(&Json_Page).expect("json page");

	let Stable_Modified = Modified(&Page_Stable);

	let (Stable_Identity, Stable_Marker) = Marker_For::Fn(
		Root,

		"maintain-manual",

		"page/Documentation/Manual/Profiles/debug-mountain.md",
	)
	.expect("stable page marker");

	assert_eq!(Stable_Marker.Outputs.len(), 1);

	assert_eq!(
		Stable_Marker.Outputs[0].At,

		"Documentation/Manual/Profiles/debug-mountain.md"
	);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("warm manual"),

		false
	);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Manual"),

		Cache_Status::Hit,

		Why_Rebuilt::Current,

		false,
	);

	assert_eq!(Modified(&Page_Stable), Stable_Modified);

	let Pairings = Root.join(".config/land/profiles.toml");

	let Text = std::fs::read_to_string(&Pairings).expect("read pairings");

	let Mutated = Text.replacen(
		"[pair.debug]\ncargo_profile = \"dev\"",

		"[pair.debug]\ncargo_profile = \"release\"",

		1,
	);

	assert_ne!(Mutated, Text, "pairings fixture changed");

	std::fs::write(&Pairings, &Mutated).expect("write changed pairings");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("input-changed manual"),

		true
	);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Manual"),

		Cache_Status::Miss,

		Why_Rebuilt::Input_Changed,

		true,
	);

	assert_ne!(
		std::fs::read(&Page_Changed).expect("changed page"),

		Changed_Bytes
	);

	assert_ne!(std::fs::read(&Readme).expect("readme"), Readme_Bytes);

	assert_ne!(std::fs::read(&Json_Page).expect("json page"), Json_Bytes);

	assert_eq!(std::fs::read(&Page_Stable).expect("stable page"), Stable_Bytes);

	assert_eq!(Modified(&Page_Stable), Stable_Modified);

	let (Stable_Identity_After, _) = Marker_For::Fn(
		Root,

		"maintain-manual",

		"page/Documentation/Manual/Profiles/debug-mountain.md",
	)
	.expect("stable page marker after input change");

	assert_eq!(
		Stable_Identity_After.Input_Digest,

		Stable_Identity.Input_Digest
	);

	let Changed_After_Input = Modified(&Page_Changed);

	Evict_Marker(Root, "maintain-manual", "render");

	std::fs::remove_file(&Page_Stable).expect("remove stable page");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("deleted-page manual"),

		true
	);

	assert_eq!(
		std::fs::read(&Page_Stable).expect("restored page"),

		Stable_Bytes
	);

	assert_eq!(Modified(&Page_Changed), Changed_After_Input);

	let Template = Root.join(
		"Element/Maintain/Manual/Source/Text/Profiles/debug-mountain.md.template",
	);

	let Template_Text =
		std::fs::read_to_string(&Template).expect("read template");

	std::fs::write(
		&Template,

		format!("{Template_Text}\n\nIncremental template marker.\n"),
	)
	.expect("write template");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("template-changed manual"),

		true
	);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Manual"),

		Cache_Status::Miss,

		Why_Rebuilt::Input_Changed,

		true,
	);

	assert!(
		std::fs::read_to_string(&Page_Stable)
			.expect("template page")
			.contains("Incremental template marker.")
	);

	assert_eq!(Modified(&Page_Changed), Changed_After_Input);

	let Fresh = Scratch_Temp("manual-incremental-fresh");

	let _Fresh_Environment = Environment::Cache::Fn(&Fresh.Root, true);

	Prepare_Manual_Root(&Fresh.Root);

	Copy_File(&Pairings, &Fresh.Root.join(".config/land/profiles.toml"));

	Copy_File(
		&Template,

		&Fresh.Root.join(
			"Element/Maintain/Manual/Source/Text/Profiles/debug-mountain.md.template",
		),
	);

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(&Fresh.Root, false, false)
			.expect("fresh cold manual"),

		true
	);

	let Left =
		Hosted::Digest::Tree::Directory(&Root.join("Documentation/Manual"))
			.expect("incremental manual tree")
			.0;

	let Right = Hosted::Digest::Tree::Directory(
		&Fresh.Root.join("Documentation/Manual"),
	)
	.expect("fresh manual tree")
	.0;

	assert_eq!(Left, Right, "incremental manual equals cold manual");
}

#[test]
fn TemplateProfilesCacheIsIncrementalPerOutputAndEquivalent() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("template-profiles");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	Prepare_Manual_Root(Root);

	let Dir = Root.join(".config/land/generated/profiles");

	let Debug_Path = Dir.join("debug.toml");

	let Stable_Path = Dir.join("debug-mountain.toml");

	let Pairings_Path = Root.join(".config/land/generated/pairings.toml");

	let Aliases_Path = Root.join(".config/land/generated/aliases.toml");

	let Descriptors_Path =
		Root.join(".config/land/generated/Profile_Descriptors.rs");

	assert_eq!(
		LibraryMaintain::Template::Profiles::Project::Fn(Root, false)
			.expect("cold profiles"),

		true
	);

	assert!(Debug_Path.is_file());

	assert!(Stable_Path.is_file());

	assert!(Pairings_Path.is_file());

	assert!(Aliases_Path.is_file());

	assert!(Descriptors_Path.is_file());

	let Debug_Bytes = std::fs::read(&Debug_Path).expect("debug profile");

	let Stable_Bytes = std::fs::read(&Stable_Path).expect("stable profile");

	let Pairings_Bytes = std::fs::read(&Pairings_Path).expect("pairings");

	let Stable_Modified = Modified(&Stable_Path);

	assert!(
		Marker_For::Fn(Root, "maintain-template", "profile/debug").is_some()
	);

	assert_eq!(
		LibraryMaintain::Template::Profiles::Project::Fn(Root, false)
			.expect("warm profiles"),

		false
	);

	assert_eq!(Modified(&Stable_Path), Stable_Modified);

	let Pairings = Root.join(".config/land/profiles.toml");

	let Text = std::fs::read_to_string(&Pairings).expect("read pairings");

	let Mutated = Text.replacen(
		"[pair.debug]\ncargo_profile = \"dev\"",

		"[pair.debug]\ncargo_profile = \"release\"",

		1,
	);

	assert_ne!(Mutated, Text, "pairings fixture changed");

	std::fs::write(&Pairings, &Mutated).expect("write changed pairings");

	assert_eq!(
		LibraryMaintain::Template::Profiles::Project::Fn(Root, false)
			.expect("input-changed profiles"),

		true
	);

	assert_ne!(std::fs::read(&Debug_Path).expect("debug profile"), Debug_Bytes);

	assert_eq!(
		std::fs::read(&Stable_Path).expect("stable profile"),

		Stable_Bytes
	);

	assert_eq!(Modified(&Stable_Path), Stable_Modified);

	assert_ne!(
		std::fs::read(&Pairings_Path).expect("pairings"),

		Pairings_Bytes
	);

	let Debug_Modified_After = Modified(&Debug_Path);

	std::fs::remove_file(&Stable_Path).expect("remove stable profile");

	assert_eq!(
		LibraryMaintain::Template::Profiles::Project::Fn(Root, false)
			.expect("deleted-output profiles"),

		true
	);

	assert_eq!(
		std::fs::read(&Stable_Path).expect("restored profile"),

		Stable_Bytes
	);

	assert_eq!(Modified(&Debug_Path), Debug_Modified_After);

	let Fresh = Scratch_Temp("template-profiles-fresh");

	let _Fresh_Environment = Environment::Cache::Fn(&Fresh.Root, true);

	Prepare_Manual_Root(&Fresh.Root);

	Copy_File(&Pairings, &Fresh.Root.join(".config/land/profiles.toml"));

	assert_eq!(
		LibraryMaintain::Template::Profiles::Project::Fn(&Fresh.Root, false)
			.expect("fresh cold profiles"),

		true
	);

	let Left =
		Hosted::Digest::Tree::Directory(&Root.join(".config/land/generated"))
			.expect("incremental profile tree")
			.0;

	let Right = Hosted::Digest::Tree::Directory(
		&Fresh.Root.join(".config/land/generated"),
	)
	.expect("fresh profile tree")
	.0;

	assert_eq!(Left, Right, "incremental profiles equal cold profiles");

	let Disabled = Scratch_Temp("template-profiles-disabled");

	let _Disabled_Environment = Environment::Cache::Fn(&Disabled.Root, false);

	Prepare_Manual_Root(&Disabled.Root);

	assert_eq!(
		LibraryMaintain::Template::Profiles::Project::Fn(&Disabled.Root, false)
			.expect("disabled profiles"),

		true
	);

	assert_eq!(
		Marker_Count::Fn(&Disabled.Root, "maintain-template", "profile/debug"),

		0
	);
}

#[test]
fn TemplateProjectionsCacheColdWarmAndRepair() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("template-projections");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	Prepare_Manual_Root(Root);

	let NPMrc = Root.join(".npmrc");

	assert_eq!(
		::TemplateCore::NPMrc::Write::Fn(Root, false).expect("cold npmrc"),

		true
	);

	let NPMrc_Bytes = std::fs::read(&NPMrc).expect("npmrc bytes");

	let NPMrc_Modified = Modified(&NPMrc);

	assert_eq!(
		::TemplateCore::NPMrc::Write::Fn(Root, false).expect("warm npmrc"),

		false
	);

	assert_eq!(Modified(&NPMrc), NPMrc_Modified);

	std::fs::remove_file(&NPMrc).expect("remove npmrc");

	assert_eq!(
		::TemplateCore::NPMrc::Write::Fn(Root, false).expect("restored npmrc"),

		true
	);

	assert_eq!(
		std::fs::read(&NPMrc).expect("restored npmrc bytes"),

		NPMrc_Bytes
	);

	let Cargo_Config = Root.join(".cargo/config.toml");

	assert_eq!(
		::TemplateCore::CargoConfig::Project::Write::Fn(Root, false)
			.expect("cold cargo config"),

		true
	);

	let Cargo_Bytes = std::fs::read(&Cargo_Config).expect("cargo config bytes");

	assert_eq!(
		::TemplateCore::CargoConfig::Project::Write::Fn(Root, false)
			.expect("warm cargo config"),

		false
	);

	std::fs::remove_file(&Cargo_Config).expect("remove cargo config");

	assert_eq!(
		::TemplateCore::CargoConfig::Project::Write::Fn(Root, false)
			.expect("restored cargo config"),

		true
	);

	assert_eq!(
		std::fs::read(&Cargo_Config).expect("restored cargo config bytes"),

		Cargo_Bytes
	);

	let Tsconfig = Root.join("Element/Common/tsconfig.check.json");

	std::fs::write(&Tsconfig, "stale\n").expect("stale tsconfig");

	assert_eq!(
		::TemplateCore::TsconfigCheck::Write::Fn(Root, false)
			.expect("cold tsconfig"),

		true
	);

	let Tsconfig_Bytes = std::fs::read(&Tsconfig).expect("tsconfig bytes");

	assert_eq!(
		::TemplateCore::TsconfigCheck::Write::Fn(Root, false)
			.expect("warm tsconfig"),

		false
	);

	std::fs::write(&Tsconfig, "stale\n").expect("tampered tsconfig");

	assert_eq!(
		::TemplateCore::TsconfigCheck::Write::Fn(Root, false)
			.expect("repaired tsconfig"),

		true
	);

	assert_eq!(
		std::fs::read(&Tsconfig).expect("repaired tsconfig bytes"),

		Tsconfig_Bytes
	);
}

#[test]
fn DerivationCatalogEmitCheckCachesColdWarmAndDisabledCache() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("derivation-catalog");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Domain = "tools.build-config";

	let Check_Stage = format!("{Domain}.Check");

	Capture::Clear::Fn();

	assert!(
		LibraryMaintain::Derivation::Catalog::Emit_One(
			Domain,

			&Hosted::Derivation::Machine::New(),

			Root,
		)
		.expect("registered derivation row")
		.expect("cold derivation emit")
		.is_empty()
	);

	let Cold = Capture::Last::Fn(Domain);

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, false);

	let (Identity, Marker) =
		Marker_For::Fn(Root, "maintain-derivation", Domain)
			.expect("derivation marker");

	assert_eq!(Marker.Generator, "tools.build-config@1");

	assert_eq!(Marker.Outputs.len(), 1);

	assert_eq!(
		Marker.Outputs[0].At,

		Hosted::Derivation::Output_Identity_At(Domain)
	);

	Capture::Clear::Fn();

	assert!(
		LibraryMaintain::Derivation::Catalog::Emit_One(
			Domain,

			&Hosted::Derivation::Machine::New(),

			Root,
		)
		.expect("registered derivation row")
		.expect("warm derivation emit")
		.is_empty()
	);

	let Warm = Capture::Last::Fn(Domain);

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	Capture::Clear::Fn();

	assert!(
		LibraryMaintain::Derivation::Catalog::Check_One(
			Domain,

			&Hosted::Derivation::Machine::New(),

			Root,
		)
		.expect("registered derivation row")
		.expect("warm derivation check")
		.is_empty()
	);

	let Checked = Capture::Last::Fn(&Check_Stage);

	Assert_Stage(&Checked, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Generator::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Configuration::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Input::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Input change: a declared fingerprint file enters the key and the next
	// emit misses with Input_Changed, records the new identity row and hits
	// again on the following run.
	Scratch::Write::Fn(Root, ".cargo/config.toml", "[build]\njobs = 1\n");

	Capture::Clear::Fn();

	assert!(
		LibraryMaintain::Derivation::Catalog::Emit_One(
			Domain,

			&Hosted::Derivation::Machine::New(),

			Root,
		)
		.expect("registered derivation row")
		.expect("input-changed derivation emit")
		.is_empty()
	);

	let Input_Changed = Capture::Last::Fn(Domain);

	Assert_Stage(
		&Input_Changed,

		Cache_Status::Miss,

		Why_Rebuilt::Input_Changed,

		false,
	);

	let (Changed_Identity, _) =
		Marker_For::Fn(Root, "maintain-derivation", Domain)
			.expect("updated derivation marker");

	assert_ne!(Changed_Identity.Input_Digest, Identity.Input_Digest);

	Capture::Clear::Fn();

	assert!(
		LibraryMaintain::Derivation::Catalog::Emit_One(
			Domain,

			&Hosted::Derivation::Machine::New(),

			Root,
		)
		.expect("registered derivation row")
		.expect("healed derivation emit")
		.is_empty()
	);

	Assert_Stage(
		&Capture::Last::Fn(Domain),

		Cache_Status::Hit,

		Why_Rebuilt::Current,

		false,
	);

	// Cache disabled: Emit_One and Check_One still derive, report
	// Uncached/Cache_Disabled and record no marker.
	let Disabled = Scratch_Temp("derivation-catalog-disabled");

	let _Disabled_Environment = Environment::Cache::Fn(&Disabled.Root, false);

	Capture::Clear::Fn();

	assert!(
		LibraryMaintain::Derivation::Catalog::Emit_One(
			Domain,

			&Hosted::Derivation::Machine::New(),

			&Disabled.Root,
		)
		.expect("registered derivation row")
		.expect("disabled derivation emit")
		.is_empty()
	);

	let Disabled_Emit = Capture::Last::Fn(Domain);

	Assert_Stage(
		&Disabled_Emit,

		Cache_Status::Uncached,

		Why_Rebuilt::Cache_Disabled,

		false,
	);

	assert_eq!(
		Marker_Count::Fn(&Disabled.Root, "maintain-derivation", Domain),

		0
	);

	Capture::Clear::Fn();

	assert!(
		LibraryMaintain::Derivation::Catalog::Check_One(
			Domain,

			&Hosted::Derivation::Machine::New(),

			&Disabled.Root,
		)
		.expect("registered derivation row")
		.expect("disabled derivation check")
		.is_empty()
	);

	let Disabled_Check = Capture::Last::Fn(&Check_Stage);

	Assert_Stage(
		&Disabled_Check,

		Cache_Status::Uncached,

		Why_Rebuilt::Cache_Disabled,

		false,
	);

	assert_eq!(
		Marker_Count::Fn(&Disabled.Root, "maintain-derivation", Domain),

		0
	);
}

#[test]
fn ProvenanceWriteRunCachesColdWarmAndExplainsChanges() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("provenance");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	// Seed the generation registry section the manifest records as a ledger
	// output so the cold and warm semantic manifest fingerprints are stable.
	LibraryMaintain::Registry::Projection::Publish(Root)
		.expect("seed generation registry section");

	// One declared ledger input makes the semantic manifest fingerprint
	// concrete on the scratch root without touching the repository tree.
	Scratch::Write::Fn(Root, "Element/Sky/Public/product.json", "{\"a\":1}\n");

	Capture::Clear::Fn();

	let Cold = LibraryMaintain::Provenance::Run::Fn(Root, false)
		.expect("cold provenance");

	assert!(Cold.Changed);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Provenance"),

		Cache_Status::Miss,

		Why_Rebuilt::Cold,

		true,
	);

	let (Identity, Marker) =
		Marker_For::Fn(Root, "maintain-provenance", "write")
			.expect("provenance write marker");

	assert_eq!(Marker.Outputs.len(), 2);

	assert_eq!(
		Marker.Outputs[0].At,

		"Target/Knowledge.redb#DerivedProvenanceLedger"
	);

	assert_eq!(
		Marker.Outputs[1].At,

		"Target/Knowledge.redb#DerivedGenerationRegistry"
	);

	assert_eq!(Marker.Generator, "Maintain.Provenance@1");

	let Store = Store_Path(Root);

	let Before = Modified(&Store);

	Capture::Clear::Fn();

	let Warm = LibraryMaintain::Provenance::Run::Fn(Root, false)
		.expect("warm provenance");

	assert!(!Warm.Changed);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Provenance"),

		Cache_Status::Hit,

		Why_Rebuilt::Current,

		false,
	);

	assert_eq!(
		Before,

		Modified(&Store),

		"a warm hit must not rewrite the store"
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Generator::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Configuration::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Input::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared_Outputs_Current(
				Root, Outputs,
			)
		}),

		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Input change: the declared input digest changes the Deriver base key.
	Scratch::Write::Fn(Root, "Element/Sky/Public/product.json", "{\"a\":2}\n");

	Capture::Clear::Fn();

	let Changed = LibraryMaintain::Provenance::Run::Fn(Root, false)
		.expect("input-changed provenance");

	assert!(Changed.Changed);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Provenance"),

		Cache_Status::Miss,

		Why_Rebuilt::Input_Changed,

		true,
	);

	let (Changed_Identity, _) =
		Marker_For::Fn(Root, "maintain-provenance", "write")
			.expect("updated provenance marker");

	assert_ne!(Changed_Identity.Input_Digest, Identity.Input_Digest);

	Capture::Clear::Fn();

	let Healed = LibraryMaintain::Provenance::Run::Fn(Root, false)
		.expect("healed provenance");

	assert!(!Healed.Changed);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Provenance"),

		Cache_Status::Hit,

		Why_Rebuilt::Current,

		false,
	);

	// Clearing only the provenance ledger section keeps the semantic manifest
	// fingerprint stable; the recorded section object restores the rows and
	// the run hits without rewriting the manifest.
	Store::Derived::Replace::Fn(
		&Store,

		Store::Derived::Kind::DerivedKindEnum::ProvenanceLedger,

		&[],
	)
	.expect("clear provenance ledger section");

	Capture::Clear::Fn();

	let Restored = LibraryMaintain::Provenance::Run::Fn(Root, false)
		.expect("restored provenance");

	assert!(!Restored.Changed);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Provenance"),

		Cache_Status::Hit,

		Why_Rebuilt::Current,

		false,
	);

	assert!(
		!Store::Derived::Read::Fn(
			&Store,

			Store::Derived::Kind::DerivedKindEnum::ProvenanceLedger,
		)
		.expect("restored provenance rows")
		.is_empty()
	);

	// Clearing the section and removing its recorded object misses with
	// Output_Missing and rebuilds.
	let (_, Current_Marker) =
		Marker_For::Fn(Root, "maintain-provenance", "write")
			.expect("current provenance marker");

	for Each in &Current_Marker.Outputs {
		if Each.At == "Target/Knowledge.redb#DerivedProvenanceLedger" {
			Remove_Output_Object(Root, Each);
		}
	}

	Store::Derived::Replace::Fn(
		&Store,

		Store::Derived::Kind::DerivedKindEnum::ProvenanceLedger,

		&[],
	)
	.expect("clear provenance ledger section");

	Capture::Clear::Fn();

	let Rebuilt = LibraryMaintain::Provenance::Run::Fn(Root, false)
		.expect("rebuilt provenance");

	assert!(Rebuilt.Changed);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Provenance"),

		Cache_Status::Miss,

		Why_Rebuilt::Output_Missing,

		true,
	);

	// Cache disabled: the body still runs, reports Uncached/Cache_Disabled
	// and records no marker.
	let Disabled = Scratch_Temp("provenance-disabled");

	let _Disabled_Environment = Environment::Cache::Fn(&Disabled.Root, false);

	Scratch::Write::Fn(&Disabled.Root, "Element/Sky/Public/product.json", "{}");

	Capture::Clear::Fn();

	let Uncached = LibraryMaintain::Provenance::Run::Fn(&Disabled.Root, false)
		.expect("disabled provenance");

	assert!(Uncached.Changed);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Provenance"),

		Cache_Status::Uncached,

		Why_Rebuilt::Cache_Disabled,

		true,
	);

	assert_eq!(
		Marker_Count::Fn(&Disabled.Root, "maintain-provenance", "write"),

		0
	);
}

#[test]
fn GateStageCachesColdWarmAndExplainsChanges() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("gate");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Outcomes = || {
		vec![
			LibraryMaintain::Gate::Outcome::GateOutcomeRow {
				Name: String::from("Alpha"),

				Passed: true,

				Detail: String::from("ok"),
			},

			LibraryMaintain::Gate::Outcome::GateOutcomeRow {
				Name: String::from("Beta"),

				Passed: true,

				Detail: String::from("ok"),
			},
		]
	};

	// Canonical outcome codec round-trips tabs, newlines and length fields.
	let Edge = vec![LibraryMaintain::Gate::Outcome::GateOutcomeRow {
		Name: String::from("Edge"),

		Passed: false,

		Detail: String::from("a\tb\nc"),
	}];

	let Encoded = LibraryMaintain::Gate::Stage::Encode_Outcomes(&Edge);

	assert_eq!(
		LibraryMaintain::Gate::Stage::Decode_Outcomes(&Encoded)
			.expect("decode"),

		Edge
	);

	assert!(LibraryMaintain::Gate::Stage::Decode_Outcomes(b"bad").is_none());

	assert_eq!(
		LibraryMaintain::Gate::Stage::Digest_Outcomes(&Outcomes()),

		Hosted::Digest::Bytes::Fn(
			&LibraryMaintain::Gate::Stage::Encode_Outcomes(&Outcomes())
		)
	);

	let Config = LibraryMaintain::Gate::Stage::Configuration_Digest(&[
		("stage", "maintain-gate"),

		("schema", LibraryMaintain::Gate::Stage::Schema),

		("gate", "test"),
	]);

	let Bumped = LibraryMaintain::Gate::Stage::Configuration_Digest(&[
		("stage", "maintain-gate"),

		("schema", LibraryMaintain::Gate::Stage::Schema),

		("gate", "other"),
	]);

	let Calls = AtomicUsize::new(0);

	let Run = |Input: &str, Configuration: &str| {
		let Calls = &Calls;

		LibraryMaintain::Gate::Stage::Run(
			Root,

			"gate",

			Input,

			Configuration,

			|| {
				Calls.fetch_add(1, Ordering::Relaxed);

				Outcomes()
			},
		)
	};

	let (First, Cache, Why, Input_Digest, Output_Digest) =
		Run("input-1", &Config);

	assert_eq!(First, Outcomes());

	assert_eq!(Cache, Cache_Status::Miss);

	assert_eq!(Why, Why_Rebuilt::Cold);

	assert_eq!(Calls.load(Ordering::Relaxed), 1);

	assert_eq!(Input_Digest.as_deref(), Some("input-1"));

	assert!(Output_Digest.is_some());

	let (_, Marker) = Marker_For::Fn(Root, "maintain-gate", "gate")
		.expect("gate outcome marker");

	assert_eq!(Marker.Outputs.len(), 1);

	assert_eq!(
		Marker.Outputs[0].At,

		LibraryMaintain::Gate::Stage::Outcome_At("gate")
	);

	assert_eq!(Marker.Generator, LibraryMaintain::Gate::Stage::Generator());

	// Warm: the recorded outcome object verifies and the body is skipped.
	let (Second, Cache, Why, ..) = Run("input-1", &Config);

	assert_eq!(Second, Outcomes());

	assert_eq!(Cache, Cache_Status::Hit);

	assert_eq!(Why, Why_Rebuilt::Current);

	assert_eq!(Calls.load(Ordering::Relaxed), 1);

	// Input change: a new semantic input digest misses and records again.
	let (_, Cache, Why, ..) = Run("input-2", &Config);

	assert_eq!(Cache, Cache_Status::Miss);

	assert_eq!(Why, Why_Rebuilt::Input_Changed);

	assert_eq!(Calls.load(Ordering::Relaxed), 2);

	// Configuration change: the configuration digest enters the identity.
	let (_, Cache, Why, ..) = Run("input-2", &Bumped);

	assert_eq!(Cache, Cache_Status::Miss);

	assert_eq!(Why, Why_Rebuilt::Configuration_Changed);

	assert_eq!(Calls.load(Ordering::Relaxed), 3);

	// Removing the content-addressed outcome object misses with
	// Output_Missing and reruns the body.
	let (_, Marker) = Marker_For::Fn(Root, "maintain-gate", "gate")
		.expect("updated gate marker");

	Remove_Output_Object(Root, &Marker.Outputs[0]);

	let (_, Cache, Why, ..) = Run("input-2", &Bumped);

	assert_eq!(Cache, Cache_Status::Miss);

	assert_eq!(Why, Why_Rebuilt::Output_Missing);

	assert_eq!(Calls.load(Ordering::Relaxed), 4);

	let (_, Cache, ..) = Run("input-2", &Bumped);

	assert_eq!(Cache, Cache_Status::Hit);

	assert_eq!(Calls.load(Ordering::Relaxed), 4);

	// Failed outcomes are never recorded: the gate reruns instead of
	// replaying a failure.
	let Failed = LibraryMaintain::Gate::Stage::Run(
		Root,

		"failing",

		"input-1",

		&Config,

		|| {
			vec![LibraryMaintain::Gate::Outcome::GateOutcomeRow {
				Name: String::from("Broken"),

				Passed: false,

				Detail: String::from("refused"),
			}]
		},
	);

	assert_eq!(Failed.1, Cache_Status::Miss);

	assert_eq!(Failed.2, Why_Rebuilt::Cold);

	assert!(Failed.4.is_none());

	assert_eq!(Marker_Count::Fn(Root, "maintain-gate", "failing"), 0);

	// Disabled cache: the body runs, reports Uncached/Cache_Disabled and
	// writes no marker.
	let Disabled = Scratch_Temp("gate-disabled");

	let _Disabled_Environment = Environment::Cache::Fn(&Disabled.Root, false);

	let Disabled_Calls = AtomicUsize::new(0);

	let (_, Cache, Why, _, Output) = LibraryMaintain::Gate::Stage::Run(
		&Disabled.Root,

		"gate",

		"input-1",

		&Config,

		|| {
			Disabled_Calls.fetch_add(1, Ordering::Relaxed);

			Outcomes()
		},
	);

	assert_eq!(Cache, Cache_Status::Uncached);

	assert_eq!(Why, Why_Rebuilt::Cache_Disabled);

	assert_eq!(Disabled_Calls.load(Ordering::Relaxed), 1);

	assert!(Output.is_none());

	assert_eq!(Marker_Count::Fn(&Disabled.Root, "maintain-gate", "gate"), 0);
}

#[test]
fn CodegenRunPerFileSkipsUnchangedRewritesChangedAndRestoresDeleted() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-per-file");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Codegen::Engine::Verb::EngineVerbEnum::DirectoryFence;

	let Outputs = [
		"Element/Maintain/Configuration/Source/Gate/Shell/Skip.rs",

		"Element/Maintain/RunWatcher/Source/Skip.rs",

		"Element/Exchange/Configuration/Source/Atlas/Skip.rs",
	];

	let Input_Path =
		"Element/Maintain/Runtime/Source/Runtime/Walk/Skip/Build.rs";

	Scratch::Write::Fn(Root, Input_Path, "// seed declared input\n");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold codegen run"),

		true
	);

	let Original: Vec<(PathBuf, Vec<u8>, std::time::SystemTime)> = Outputs
		.iter()
		.map(|Relative| {
			let At = Root.join(Relative);

			let Bytes = std::fs::read(&At).expect("declared output written");

			let Modified_At = Modified(&At);

			(At, Bytes, Modified_At)
		})
		.collect();

	// One changed output: tamper the middle artifact and drop its cached object
	// so the verb cache misses Output_Changed and the generator runs; the
	// per-file pre-render cache rewrites only that artifact.
	std::fs::write(&Original[1].0, b"tampered output\n").expect("tamper");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("codegen marker");

	let Tampered_Output = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[1])
		.expect("tampered output row");

	Remove_Output_Object(Root, Tampered_Output);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("per-file changed codegen run"),

		true
	);

	let Changed = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(
		&Changed,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Changed,

		true,
	);

	assert_eq!(
		std::fs::read(&Original[1].0).expect("rewritten output"),

		Original[1].1
	);

	for Index in [0usize, 2usize] {
		assert_eq!(
			Modified(&Original[Index].0),

			Original[Index].2,

			"unchanged sibling rewrote"
		);
	}

	// One deleted output: remove the first artifact and its cached object; the
	// verb misses Output_Missing and the per-file cache restores only that
	// artifact while the sibling artifacts stay untouched.
	let Before_Delete = [Modified(&Original[1].0), Modified(&Original[2].0)];

	std::fs::remove_file(&Original[0].0).expect("delete output");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("updated codegen marker");

	let Deleted_Output = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[0])
		.expect("deleted output row");

	Remove_Output_Object(Root, Deleted_Output);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("per-file deleted codegen run"),

		true
	);

	let Restored = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(
		&Restored,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Missing,

		true,
	);

	assert_eq!(
		std::fs::read(&Original[0].0).expect("restored output"),

		Original[0].1
	);

	assert_eq!(Modified(&Original[1].0), Before_Delete[0], "sibling rewrote");

	assert_eq!(Modified(&Original[2].0), Before_Delete[1], "sibling rewrote");
}

#[test]
fn CodegenRunDeletesStaleOutputsAndDryRunReportsWithoutDeleting() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-stale");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Codegen::Engine::Verb::EngineVerbEnum::DirectoryFence;

	let Outputs = [
		"Element/Maintain/Configuration/Source/Gate/Shell/Skip.rs",

		"Element/Maintain/RunWatcher/Source/Skip.rs",

		"Element/Exchange/Configuration/Source/Atlas/Skip.rs",
	];

	let Input_Path =
		"Element/Maintain/Runtime/Source/Runtime/Walk/Skip/Build.rs";

	Scratch::Write::Fn(Root, Input_Path, "// seed declared input\n");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold codegen run"),

		true
	);

	let (Identity, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("codegen marker");

	// Seed the verb slot with a previous marker that recorded an extra
	// plain-file output the current declaration no longer lists, under an older
	// input digest.
	let Stale_Relative =
		"Element/Maintain/Configuration/Source/Gate/Shell/Stale.rs";

	let Stale_At =
		Scratch::Write::Fn(Root, Stale_Relative, "// stale generated output\n");

	let Stale_Digest =
		Hosted::Digest::File::Fn(&Stale_At).expect("stale digest");

	let mut Old_Outputs = Marker.Outputs.clone();

	Old_Outputs.push(Output {
		At: String::from(Stale_Relative),

		Digest: Stale_Digest,
	});

	let Old_Identity = Identity.clone().With_Input("previous-input-digest");

	let Old_Marker = Marker::New(
		"Codegen.DirectoryFence",

		&Old_Identity,

		&Digest_Outputs(&Old_Outputs),

		Old_Outputs,
	);

	assert!(
		Hosted::Stage::Cache::Record(
			&Manager_Of(Root),

			Root,

			&Old_Identity,

			&Old_Marker,
		),

		"seed previous marker"
	);

	// Dry run: reports the stale output without deleting it and records
	// nothing.
	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, true)
			.expect("dry stale codegen run"),

		true
	);

	assert!(Stale_At.is_file(), "a dry run must not delete the stale output");

	let Dry = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(
		&Dry,

		Cache_Status::Miss,

		Why_Rebuilt::Configuration_Changed,

		true,
	);

	let (After_Dry, After_Dry_Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("marker after dry run");

	assert_eq!(After_Dry, Old_Identity);

	assert_eq!(After_Dry_Marker.Outputs.len(), Outputs.len() + 1);

	// Real run: deletes the stale plain-file output, leaves the current outputs
	// untouched through the per-file cache, and records only declared outputs.
	let Before: Vec<std::time::SystemTime> =
		Outputs.iter().map(|Relative| Modified(&Root.join(Relative))).collect();

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("real stale codegen run"),

		true
	);

	assert!(!Stale_At.exists(), "the stale output is deleted");

	for (Index, Relative) in Outputs.iter().enumerate() {
		assert_eq!(
			Modified(&Root.join(Relative)),

			Before[Index],

			"current output rewrote"
		);
	}

	let Real = Capture::Last::Fn("Codegen.DirectoryFence");

	Assert_Stage(&Real, Cache_Status::Miss, Why_Rebuilt::Input_Changed, true);

	let (New_Identity, New_Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DirectoryFence")
			.expect("new codegen marker");

	assert_eq!(New_Marker.Outputs.len(), Outputs.len());

	assert!(
		New_Marker.Outputs.iter().all(|Each| Each.At != Stale_Relative),

		"the new marker records only declared outputs"
	);

	assert_ne!(New_Identity.Input_Digest, Old_Identity.Input_Digest);
}

#[test]
fn CodegenAllWavePlanIsDeterministicAndCoversEveryOperation() {

	let First = LibraryMaintain::Codegen::Engine::All::Plan::Waves();

	let Second = LibraryMaintain::Codegen::Engine::All::Plan::Waves();

	assert_eq!(First, Second, "the wave plan must be deterministic");

	let mut Seen: Vec<&'static str> =
		First.iter().flatten().map(|(Name, _)| *Name).collect();

	let mut Expected: Vec<&'static str> =
		LibraryMaintain::Codegen::Engine::All::Operations::Const
			.iter()
			.map(|(Name, _)| *Name)
			.collect();

	assert_eq!(Seen.len(), Expected.len());

	Seen.sort();

	Expected.sort();

	assert_eq!(Seen, Expected);
}

#[test]
fn CodegenEndpointPerFileBatchCachesColdWarmChangedAndRestored() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-endpoint");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Codegen::Engine::Verb::EngineVerbEnum::Endpoint;

	let Outputs = [
		"Element/Common/Configuration/Source/Generated/Endpoint.rs",

		"Element/Common/TypeScript/Generated/Endpoint.ts",

		"Element/Common/TypeScript/Generated/Endpoint/Constants.ts",
	];

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold endpoint run"),

		true
	);

	let Cold = Capture::Last::Fn("Codegen.Endpoint");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Original: Vec<(PathBuf, Vec<u8>, std::time::SystemTime)> = Outputs
		.iter()
		.map(|Relative| {
			let At = Root.join(Relative);

			let Bytes = std::fs::read(&At).expect("endpoint output written");

			let Modified_At = Modified(&At);

			(At, Bytes, Modified_At)
		})
		.collect();

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm endpoint run"),

		false
	);

	let Warm = Capture::Last::Fn("Codegen.Endpoint");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	// Tamper one output and drop its object: the batch re-renders only that
	// missed artifact while sibling mtimes stay unchanged.
	std::fs::write(&Original[1].0, b"tampered endpoint\n").expect("tamper");

	let (_, Marker) = Marker_For::Fn(Root, "maintain-codegen", "Endpoint")
		.expect("endpoint marker");

	let Tampered = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[1])
		.expect("tampered endpoint row");

	Remove_Output_Object(Root, Tampered);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("changed endpoint run"),

		true
	);

	let Changed = Capture::Last::Fn("Codegen.Endpoint");

	Assert_Stage(
		&Changed,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Changed,

		true,
	);

	assert_eq!(
		std::fs::read(&Original[1].0).expect("restored endpoint"),

		Original[1].1
	);

	for Index in [0usize, 2usize] {
		assert_eq!(
			Modified(&Original[Index].0),

			Original[Index].2,

			"unchanged endpoint sibling rewrote"
		);
	}

	// Delete one output and its object: only that artifact is restored.
	let Before_Delete = [Modified(&Original[1].0), Modified(&Original[2].0)];

	std::fs::remove_file(&Original[0].0).expect("delete endpoint");

	let (_, Marker) = Marker_For::Fn(Root, "maintain-codegen", "Endpoint")
		.expect("updated endpoint marker");

	let Deleted = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[0])
		.expect("deleted endpoint row");

	Remove_Output_Object(Root, Deleted);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("restored endpoint run"),

		true
	);

	let Restored = Capture::Last::Fn("Codegen.Endpoint");

	Assert_Stage(
		&Restored,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Missing,

		true,
	);

	assert_eq!(
		std::fs::read(&Original[0].0).expect("restored endpoint"),

		Original[0].1
	);

	assert_eq!(Modified(&Original[1].0), Before_Delete[0], "sibling rewrote");

	assert_eq!(Modified(&Original[2].0), Before_Delete[1], "sibling rewrote");
}

#[test]
fn CodegenDiagnosticRegistryPerFileVerbatimBatchCachesColdWarmChangedAndRestored()

 {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-diagnostic-registry");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Codegen::Engine::Verb::EngineVerbEnum::DiagnosticRegistry;

	let Outputs = [
		"Element/Common/TypeScript/Function/DiagnosticRegistry.ts",

		"Element/Common/TypeScript/Function/DiagnosticRegistry/Constants.ts",
	];

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold diagnostic run"),

		true
	);

	let Cold = Capture::Last::Fn("Codegen.DiagnosticRegistry");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Original: Vec<(PathBuf, Vec<u8>, std::time::SystemTime)> = Outputs
		.iter()
		.map(|Relative| {
			let At = Root.join(Relative);

			let Bytes = std::fs::read(&At).expect("diagnostic output written");

			let Modified_At = Modified(&At);

			(At, Bytes, Modified_At)
		})
		.collect();

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm diagnostic run"),

		false
	);

	let Warm = Capture::Last::Fn("Codegen.DiagnosticRegistry");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	std::fs::write(&Original[0].0, b"// tampered diagnostic\n")
		.expect("tamper");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DiagnosticRegistry")
			.expect("diagnostic marker");

	let Tampered = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[0])
		.expect("tampered diagnostic row");

	Remove_Output_Object(Root, Tampered);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("changed diagnostic run"),

		true
	);

	let Changed = Capture::Last::Fn("Codegen.DiagnosticRegistry");

	Assert_Stage(
		&Changed,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Changed,

		true,
	);

	assert_eq!(
		std::fs::read(&Original[0].0).expect("restored diagnostic"),

		Original[0].1
	);

	assert_eq!(
		Modified(&Original[1].0),

		Original[1].2,

		"unchanged diagnostic sibling rewrote"
	);

	let Before_Delete = Modified(&Original[0].0);

	std::fs::remove_file(&Original[1].0).expect("delete diagnostic");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "DiagnosticRegistry")
			.expect("updated diagnostic marker");

	let Deleted = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[1])
		.expect("deleted diagnostic row");

	Remove_Output_Object(Root, Deleted);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("restored diagnostic run"),

		true
	);

	let Restored = Capture::Last::Fn("Codegen.DiagnosticRegistry");

	Assert_Stage(
		&Restored,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Missing,

		true,
	);

	assert_eq!(
		std::fs::read(&Original[1].0).expect("restored diagnostic"),

		Original[1].1
	);

	assert_eq!(Modified(&Original[0].0), Before_Delete, "sibling rewrote");
}

#[test]
fn CodegenPathLayoutSingleOutputCachesColdWarmTamperAndDeleted() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-path-layout");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Codegen::Engine::Verb::EngineVerbEnum::PathLayout;

	let Relative = "Element/Common/TypeScript/Generated/PathLayout.ts";

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold path-layout run"),

		true
	);

	let Cold = Capture::Last::Fn("Codegen.PathLayout");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let At = Root.join(Relative);

	let Original = std::fs::read(&At).expect("path-layout output written");

	let Before = Modified(&At);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm path-layout run"),

		false
	);

	let Warm = Capture::Last::Fn("Codegen.PathLayout");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(Modified(&At), Before, "warm run rewrote the single output");

	std::fs::write(&At, b"// tampered path layout\n").expect("tamper");

	let (_, Marker) = Marker_For::Fn(Root, "maintain-codegen", "PathLayout")
		.expect("path-layout marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Relative)
		.expect("path-layout output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("tampered path-layout run"),

		true
	);

	let Changed = Capture::Last::Fn("Codegen.PathLayout");

	Assert_Stage(
		&Changed,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Changed,

		true,
	);

	assert_eq!(std::fs::read(&At).expect("restored"), Original);

	std::fs::remove_file(&At).expect("delete path layout");

	let (_, Marker) = Marker_For::Fn(Root, "maintain-codegen", "PathLayout")
		.expect("updated path-layout marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Relative)
		.expect("deleted path-layout output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("deleted path-layout run"),

		true
	);

	let Restored = Capture::Last::Fn("Codegen.PathLayout");

	Assert_Stage(
		&Restored,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Missing,

		true,
	);

	assert_eq!(std::fs::read(&At).expect("restored"), Original);
}

#[test]
fn CodegenEnvironmentDescriptorSingleOutputCachesColdWarmTamperAndDeleted() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-environment-descriptor");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Codegen::Engine::Verb::EngineVerbEnum::EnvironmentDescriptor;

	let Relative =
		"Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts";

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold environment-descriptor run"),

		true
	);

	let Cold = Capture::Last::Fn("Codegen.EnvironmentDescriptor");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let At = Root.join(Relative);

	let Original =
		std::fs::read(&At).expect("environment-descriptor output written");

	let Before = Modified(&At);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm environment-descriptor run"),

		false
	);

	let Warm = Capture::Last::Fn("Codegen.EnvironmentDescriptor");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(Modified(&At), Before, "warm run rewrote the single output");

	std::fs::write(&At, b"// tampered environment descriptor\n")
		.expect("tamper");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "EnvironmentDescriptor")
			.expect("environment-descriptor marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Relative)
		.expect("environment-descriptor output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("tampered environment-descriptor run"),

		true
	);

	let Changed = Capture::Last::Fn("Codegen.EnvironmentDescriptor");

	Assert_Stage(
		&Changed,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Changed,

		true,
	);

	assert_eq!(std::fs::read(&At).expect("restored"), Original);

	std::fs::remove_file(&At).expect("delete environment descriptor");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "EnvironmentDescriptor")
			.expect("updated environment-descriptor marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Relative)
		.expect("deleted environment-descriptor output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("deleted environment-descriptor run"),

		true
	);

	let Restored = Capture::Last::Fn("Codegen.EnvironmentDescriptor");

	Assert_Stage(
		&Restored,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Missing,

		true,
	);

	assert_eq!(std::fs::read(&At).expect("restored"), Original);
}

#[test]
fn CodegenTerminalRegistryPerFileBatchCachesColdWarmChangedAndRestored() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-terminal-registry");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Codegen::Engine::Verb::EngineVerbEnum::TerminalRegistry;

	let Outputs = [
		"Element/Common/Configuration/Source/Generated/TerminalRegistry.rs",

		"Element/Common/TypeScript/Generated/TerminalRegistry.ts",

		"Element/Common/TypeScript/Generated/TerminalRegistry/Constants.ts",
	];

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold terminal-registry run"),

		true
	);

	let Cold = Capture::Last::Fn("Codegen.TerminalRegistry");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Original: Vec<(PathBuf, Vec<u8>, std::time::SystemTime)> = Outputs
		.iter()
		.map(|Relative| {
			let At = Root.join(Relative);

			let Bytes =
				std::fs::read(&At).expect("terminal-registry output written");

			let Modified_At = Modified(&At);

			(At, Bytes, Modified_At)
		})
		.collect();

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm terminal-registry run"),

		false
	);

	let Warm = Capture::Last::Fn("Codegen.TerminalRegistry");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	std::fs::write(&Original[1].0, b"// tampered terminal registry\n")
		.expect("tamper");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "TerminalRegistry")
			.expect("terminal-registry marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[1])
		.expect("terminal-registry output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("changed terminal-registry run"),

		true
	);

	let Changed = Capture::Last::Fn("Codegen.TerminalRegistry");

	Assert_Stage(
		&Changed,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Changed,

		true,
	);

	assert_eq!(std::fs::read(&Original[1].0).expect("restored"), Original[1].1);

	for Index in [0usize, 2usize] {
		assert_eq!(
			Modified(&Original[Index].0),

			Original[Index].2,

			"unchanged terminal-registry sibling rewrote"
		);
	}

	let Before_Delete = [Modified(&Original[0].0), Modified(&Original[1].0)];

	std::fs::remove_file(&Original[2].0).expect("delete terminal registry");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "TerminalRegistry")
			.expect("updated terminal-registry marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[2])
		.expect("deleted terminal-registry row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("deleted terminal-registry run"),

		true
	);

	let Restored = Capture::Last::Fn("Codegen.TerminalRegistry");

	Assert_Stage(
		&Restored,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Missing,

		true,
	);

	assert_eq!(std::fs::read(&Original[2].0).expect("restored"), Original[2].1);

	assert_eq!(Modified(&Original[0].0), Before_Delete[0], "sibling rewrote");

	assert_eq!(Modified(&Original[1].0), Before_Delete[1], "sibling rewrote");
}

#[test]
fn CodegenEnvironmentRegistryBatchVerbatimPrunesStaleAndRestoresChanged() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-environment-registry");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Codegen::Engine::Verb::EngineVerbEnum::EnvironmentRegistry;

	let Directory = "Element/Common/TypeScript/Generated/EnvironmentRegistry";

	let Reader =
		"Element/Common/TypeScript/Generated/EnvironmentRegistry/Reader.ts";

	let Console =
		"Element/Common/TypeScript/Generated/EnvironmentRegistry/Console.ts";

	let Stale =
		"Element/Common/TypeScript/Generated/EnvironmentRegistry/Stale.ts";

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold environment-registry run"),

		true
	);

	let Cold = Capture::Last::Fn("Codegen.EnvironmentRegistry");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Reader_At = Root.join(Reader);

	let Console_At = Root.join(Console);

	let Original_Reader = std::fs::read(&Reader_At).expect("reader written");

	let Original_Console = std::fs::read(&Console_At).expect("console written");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm environment-registry run"),

		false
	);

	let Warm = Capture::Last::Fn("Codegen.EnvironmentRegistry");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	std::fs::write(&Reader_At, b"// tampered reader\n").expect("tamper");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "EnvironmentRegistry")
			.expect("environment-registry marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Reader)
		.expect("reader output row");

	Remove_Output_Object(Root, Row);

	let Console_Before = Modified(&Console_At);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("changed environment-registry run"),

		true
	);

	let Changed = Capture::Last::Fn("Codegen.EnvironmentRegistry");

	Assert_Stage(
		&Changed,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Changed,

		true,
	);

	assert_eq!(
		std::fs::read(&Reader_At).expect("restored reader"),

		Original_Reader
	);

	assert_eq!(
		Modified(&Console_At),

		Console_Before,

		"unchanged environment-registry sibling rewrote"
	);

	// A stale file under the generated directory is pruned when a miss reruns
	// the verb, while the changed Console artifact is restored.
	std::fs::write(Root.join(Stale), b"// stale owner\n").expect("stale file");

	std::fs::write(&Console_At, b"// tampered console\n")
		.expect("tamper console");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "EnvironmentRegistry")
			.expect("updated environment-registry marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Console)
		.expect("console output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("pruned environment-registry run"),

		true
	);

	let Pruned = Capture::Last::Fn("Codegen.EnvironmentRegistry");

	Assert_Stage(
		&Pruned,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Changed,

		true,
	);

	assert!(
		!Root.join(Stale).exists(),

		"stale environment-registry file pruned"
	);

	assert_eq!(
		std::fs::read(&Console_At).expect("restored console"),

		Original_Console
	);

	std::fs::remove_file(&Reader_At).expect("delete reader");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "EnvironmentRegistry")
			.expect("deleted environment-registry marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Reader)
		.expect("deleted reader row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("deleted environment-registry run"),

		true
	);

	let Restored = Capture::Last::Fn("Codegen.EnvironmentRegistry");

	Assert_Stage(
		&Restored,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Missing,

		true,
	);

	assert_eq!(
		std::fs::read(&Reader_At).expect("restored reader"),

		Original_Reader
	);

	assert!(Root.join(Directory).is_dir());
}

#[test]
fn CodegenTierSingleOutputCachesColdWarmTamperAndDeleted() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-tier");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Codegen::Engine::Verb::EngineVerbEnum::Tier;

	let Relative = "Element/Wind/Source/Utility/Tier.ts";

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold tier run"),

		true
	);

	let Cold = Capture::Last::Fn("Codegen.Tier");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let At = Root.join(Relative);

	let Original = std::fs::read(&At).expect("tier output written");

	let Before = Modified(&At);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm tier run"),

		false
	);

	let Warm = Capture::Last::Fn("Codegen.Tier");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	assert_eq!(Modified(&At), Before, "warm run rewrote the tier output");

	std::fs::write(&At, b"// tampered tier\n").expect("tamper");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "Tier").expect("tier marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Relative)
		.expect("tier output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("tampered tier run"),

		true
	);

	let Changed = Capture::Last::Fn("Codegen.Tier");

	Assert_Stage(
		&Changed,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Changed,

		true,
	);

	assert_eq!(std::fs::read(&At).expect("restored"), Original);

	std::fs::remove_file(&At).expect("delete tier");

	let (_, Marker) = Marker_For::Fn(Root, "maintain-codegen", "Tier")
		.expect("updated tier marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Relative)
		.expect("deleted tier output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("deleted tier run"),

		true
	);

	let Restored = Capture::Last::Fn("Codegen.Tier");

	Assert_Stage(
		&Restored,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Missing,

		true,
	);

	assert_eq!(std::fs::read(&At).expect("restored"), Original);
}

#[test]
fn CodegenURISchemeRegistryPerFileBatchCachesColdWarmChangedAndRestored() {

	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("codegen-uri-scheme-registry");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	let Operation =
		LibraryMaintain::Codegen::Engine::Verb::EngineVerbEnum::URISchemeRegistry;

	let Outputs = [
		"Element/Common/Configuration/Source/Generated/URISchemeRegistry.rs",

		"Element/Common/TypeScript/Generated/URISchemeRegistry.ts",

		"Element/Common/TypeScript/Generated/URISchemeRegistry/Constants.ts",
	];

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("cold uri-scheme-registry run"),

		true
	);

	let Cold = Capture::Last::Fn("Codegen.URISchemeRegistry");

	Assert_Stage(&Cold, Cache_Status::Miss, Why_Rebuilt::Cold, true);

	let Original: Vec<(PathBuf, Vec<u8>, std::time::SystemTime)> = Outputs
		.iter()
		.map(|Relative| {
			let At = Root.join(Relative);

			let Bytes =
				std::fs::read(&At).expect("uri-scheme-registry output written");

			let Modified_At = Modified(&At);

			(At, Bytes, Modified_At)
		})
		.collect();

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("warm uri-scheme-registry run"),

		false
	);

	let Warm = Capture::Last::Fn("Codegen.URISchemeRegistry");

	Assert_Stage(&Warm, Cache_Status::Hit, Why_Rebuilt::Current, false);

	std::fs::write(&Original[1].0, b"// tampered uri scheme registry\n")
		.expect("tamper");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "URISchemeRegistry")
			.expect("uri-scheme-registry marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[1])
		.expect("uri-scheme-registry output row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("changed uri-scheme-registry run"),

		true
	);

	let Changed = Capture::Last::Fn("Codegen.URISchemeRegistry");

	Assert_Stage(
		&Changed,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Changed,

		true,
	);

	assert_eq!(std::fs::read(&Original[1].0).expect("restored"), Original[1].1);

	for Index in [0usize, 2usize] {
		assert_eq!(
			Modified(&Original[Index].0),

			Original[Index].2,

			"unchanged uri-scheme-registry sibling rewrote"
		);
	}

	let Before_Delete = [Modified(&Original[0].0), Modified(&Original[1].0)];

	std::fs::remove_file(&Original[2].0).expect("delete uri scheme registry");

	let (_, Marker) =
		Marker_For::Fn(Root, "maintain-codegen", "URISchemeRegistry")
			.expect("updated uri-scheme-registry marker");

	let Row = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At == Outputs[2])
		.expect("deleted uri-scheme-registry row");

	Remove_Output_Object(Root, Row);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Codegen::Engine::Run::Fn(Root, Operation, false)
			.expect("deleted uri-scheme-registry run"),

		true
	);

	let Restored = Capture::Last::Fn("Codegen.URISchemeRegistry");

	Assert_Stage(
		&Restored,

		Cache_Status::Miss,

		Why_Rebuilt::Output_Missing,

		true,
	);

	assert_eq!(std::fs::read(&Original[2].0).expect("restored"), Original[2].1);

	assert_eq!(Modified(&Original[0].0), Before_Delete[0], "sibling rewrote");

	assert_eq!(Modified(&Original[1].0), Before_Delete[1], "sibling rewrote");
}

use TestSupport::{
	Environment,
	Scratch,
	Serial,
	Stage::{
		Bumped_Configuration,
		Bumped_Generator,
		Bumped_Input,
		Capture,
		Marker_Count,
		Marker_For,
		Probe_Why,
	},
};
