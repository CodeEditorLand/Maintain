//! # CLI::Run::Generate::Implementation::Test: Negative controls for the CLI stage-cache path
//!
//! ## Contract
//!
//! - `RefreshUsesTheStageCacheHitAndNeverAcceptsColdChangedInputOrMissingOutput`:
//!   a recorded `Maintain.Implementation` marker with a current output makes
//!   `Refresh` return `Ok(0)` on a synthetic root that has no derivation
//!   inputs, proving the cache hit skipped the derivation scan and the verb
//!   prints `current`; a cold root, a changed declared input, a changed output
//!   and a removed store all miss and run the derivation, so `Refresh` refuses
//!   the synthetic root instead of reporting current.
//! - `CompareAlwaysDerivesFreshAndNeverAcceptsACachedPass`: with the same
//!   recorded hit marker, the `--DryRun`/`--Check` comparison still runs the
//!   fresh derivation and refuses the synthetic root, proving verification does
//!   not accept a cached pass.
//! - `MUST` use temporary directories only; no test writes the repository store
//!   or runs a build.
//!
//! ## Limits
//!
//! - The synthetic root deliberately omits every derivation input: a miss
//!   therefore returns `Err` when the derivation scan starts, which is what
//!   proves the hit path skipped that scan. Full ledger derivation stays with
//!   `Implementation::Derive::Test`.

#[test]
fn RefreshUsesTheStageCacheHitAndNeverAcceptsColdChangedInputOrMissingOutput() {
	let Temp = Temp::Create("refresh");

	let Root = &Temp.Root;

	let Store_Path = Seed_Hit(Root);

	// Hit: the synthetic root has no derivation inputs, so `Ok(0)` proves the
	// non-check refresh skipped the derivation scan and prints `current`.
	assert_eq!(super::Refresh(Root).expect("cache hit refresh"), 0);

	// Cold control: a fresh root has no marker, so the refresh must derive
	// fresh instead of reporting current.
	let Cold = Temp::Create("cold");

	Store::Lifecycle::Event::Write(
		&Cold.Root.join(Common::Profile::Layout::Build::StoreFile::Const),
		&[],
	)
	.expect("create cold fact store");

	assert!(super::Refresh(&Cold.Root).is_err());

	// Input-changed control: changing one declared file changes the stage
	// identity, so the recorded marker no longer hits and the refresh derives
	// fresh instead of reusing the stale marker.
	let Presets = Root.join(
		Declared::Path("Common.RoutePresets").expect("declared presets path"),
	);

	if let Some(Parent) = Presets.parent() {
		std::fs::create_dir_all(Parent).expect("create presets directory");
	}

	std::fs::write(&Presets, "pub const X: usize = 1;\n")
		.expect("write presets");

	assert!(super::Refresh(Root).is_err());

	std::fs::remove_file(&Presets).expect("restore presets input");

	// Output-changed control: the input identity matches the marker but the
	// recorded output digest no longer does, so the refresh derives fresh.
	let Other_Rows = vec![Implementation_Row("Meta/Basis")];

	Store::Derived::Replace::Fn(
		&Store_Path,
		Store::Derived::Kind::Enum::ImplementationState,
		&Other_Rows,
	)
	.expect("change implementation output");

	assert!(super::Refresh(Root).is_err());

	// Output-missing control: removing the store makes the declared section
	// absent, so the probe refuses the marker and the refresh derives fresh.
	std::fs::remove_file(&Store_Path).expect("remove store");

	assert!(super::Refresh(Root).is_err());
}

#[test]
fn CompareAlwaysDerivesFreshAndNeverAcceptsACachedPass() {
	let Temp = Temp::Create("compare");

	let Root = &Temp.Root;

	let Store_Path = Seed_Hit(Root);

	assert_eq!(super::Refresh(Root).expect("cache hit refresh"), 0);

	// The comparison used by `--DryRun` and `--Check` must ignore the hit
	// marker and derive fresh; the synthetic root therefore fails the fresh
	// derivation instead of accepting a cached pass.
	assert!(super::Compare(Root, &Store_Path).is_err());
}

fn Seed_Hit(Root:&Path) -> PathBuf {
	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	Store::Lifecycle::Event::Write(&Store_Path, &[])
		.expect("create fact store");

	let Rows = vec![Implementation_Row("Meta/Schema")];

	Store::Derived::Replace::Fn(
		&Store_Path,
		Store::Derived::Kind::Enum::ImplementationState,
		&Rows,
	)
	.expect("seed implementation output");

	let Identity = Declared::Identity(Root, &[]).expect("stage identity");

	let Outputs = ::Generator::Provenance::Digest::Declared_Outputs(
		Root,
		&[Declared::Output],
	);

	assert_eq!(Outputs.len(), 1);

	let Parts:Vec<String> = Outputs
		.iter()
		.map(|Each| format!("{}\t{}", Each.At, Each.Digest))
		.collect();

	let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

	let Digest = Hosted::Stage::Digest_Parts(&Refs);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Marker = Hosted::Stage::Cache::Marker::New(
		Declared::Stage,
		&Identity,
		&Digest,
		Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	Store_Path
}

fn Implementation_Row(Key:&str) -> Store::Derived::Row::Type {
	Store::Derived::Row::Type {
		Kind:Store::Derived::Kind::Enum::ImplementationState,

		Key:Key.to_string(),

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

struct Temp {
	Root:PathBuf,
}

impl Temp {
	fn Create(Label:&str) -> Self {
		static NEXT:AtomicUsize = AtomicUsize::new(0);

		let Root = std::env::temp_dir().join(format!(
			"land-implementation-cli-{Label}-{}-{}",
			std::process::id(),
			NEXT.fetch_add(1, Ordering::Relaxed)
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(Root.join("Target")).expect("temp target");

		Temp { Root }
	}
}

impl Drop for Temp {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};

use ::Implementation::Declared;
