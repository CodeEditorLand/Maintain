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
		LibraryMaintain::Codegen::Engine::Verb::Enum::DirectoryFence;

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
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Configuration::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Input::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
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
			GeneratorRegistry::Ledger::Generation::Const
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
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Configuration::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Input::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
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
		&Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
			("stage", "maintain-state-authority-publish"),
			("section", StateAuthority_Section),
		]),
	);

	if Record_Marker {
		let Outputs = Generator::Provenance::Digest::Declared::Outputs::Fn(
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
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Configuration::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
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
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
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
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Output_Changed)
	);

	// Output missing: removing the store removes the section.
	std::fs::remove_file(&Store).expect("remove store");

	assert_eq!(
		Probe_Why::Fn(Root, &Identity, |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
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
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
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
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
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

	let Outputs = Generator::Provenance::Digest::Declared::Outputs::Fn(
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
				Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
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
				Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
					Root, Outputs,
				)
			}
		),
		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Input::Fn(&Marker_Identity), |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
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
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Configuration::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Input::Fn(&Identity), |Outputs| {
			Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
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

