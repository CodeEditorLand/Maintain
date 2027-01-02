//! # Derivation::SourceInventory: the canonical first-party source-inventory derivation
//!
//! ## Contract
//!
//! - `Domain` implements `Hosted::Derivation::Domain` id `Maintain.SourceInventory`
//!   version `source-inventory/1`: it walks every first-party `.rs`/`.ts` file
//!   under `Element`, `Substrate` and `TelemetryStack` through
//!   `Hosted::Scan`, parses Rust through `syn::parse_file` plus the typed
//!   declaration-macro contract table and TypeScript through
//!   `Syntactic::TypeScript::Parse::File::Fn` plus OXC traversal, reads Cargo
//!   manifest feature/target facts through `Cargo`, and returns one Carrier
//!   `Ontology::Migration::Inventory::Snapshot` with deterministic file, module,
//!   declaration, test, item, import, export, crate, Cargo feature and Cargo
//!   target rows. The added families are additive: the single `SourceInventory`
//!   derived kind, its declared columns, tag and schema version are unchanged
//!   and `RowKind` discriminates the family in redb.
//! - Parsing is content-addressed incremental: `Cache` keys each file parse by
//!   root/path/content digest/crate/module path/origin/file-set digest, so
//!   repeated derivations and validators in one process reuse unchanged parses
//!   and never reuse a stale digest; `Derive_Snapshot` uses the process-global
//!   cache while `Derive_Snapshot_Uncached`/`Derive_Snapshot_Cached` expose fresh
//!   and explicit-cache entry points.
//! - `Query` is the typed query facade for gates, validators and anchors:
//!   presence checks over derived file rows (`Require_Files`), digest and
//!   exact-freshness checks over derived file rows (`File_Digest`,
//!   `File_Matches_Text`), anchor resolution (`Require_Anchors`), test-anchor
//!   resolution (`Require_Test_Anchors`) and module-target resolution
//!   (`Require_Module_Target`) over the Snapshot typed-row lookups; no ad-hoc
//!   regex or `include_str!` source reads.
//! - `Test_Registry` is the canonical typed test registry and anchor owner over
//!   the derived `Tests` rows (also published as redb `SourceInventory`
//!   `Test/<Path>#<Name>` rows): typed references grouped by `TestKind`,
//!   resolution and fail-closed anchor validation for registry rows and tests.
//! - `File_Facts` is the canonical file path/byte/hash fact projection: one
//!   `Hosted::Scan::File::Digest`/`Text` engine (the same used for Snapshot
//!   `FileRow.Digest`/`Bytes`), certificate `File`/`Missing` digest rows,
//!   directory file lists and ordered fingerprint input lists, plus Snapshot
//!   `FileRow` lookup; FeatureCore directory fingerprints, FeatureMatrix
//!   certificate inputs and Ownership digest/read consumers build on it.
//! - `Output` carries the snapshot, its canonical `Hosted::Digest::Rows` digest
//!   and every row-family count; `Encode`/`Decode` persist the typed output for
//!   the shared derivation cache and no generated Rust/TS data shard is emitted.
//! - `Publish(Root)` derives one snapshot and publishes the single compact
//!   `SourceInventory` derived kind (`DerivedSourceInventory` table) through
//!   `Store::Derived::SourceInventory::Publish`. `Check(Root)` re-derives and
//!   compares the fresh count/digest against the published redb rows/metadata,
//!   failing closed on missing, stale or tampered publication. The persisted
//!   kind is the explicit CLI cache only (no catalog row, no derivation gate).
//! - `Regen_Command` is `cargo run -q -p Maintain -- SourceInventory` (the CLI
//!   verb calls `Publish`/`Check` directly).
//!
//! ## Limits
//!
//! - Derive is pure and writes nothing; publication lives in `Publish`/the
//!   catalog Emit behavior and freshness comparison in `Check`.

pub mod Cache;

pub mod Cargo;

pub mod Crates;

pub mod Finalize;

pub mod File_Facts;

pub mod Docs;

pub mod Generated;

pub mod Paths;

pub mod Rust;

pub mod Query;

pub mod Scan;

pub mod Test_Registry;

pub mod TypeScript;

#[cfg(test)]
mod Test;

/// Stable derivation domain id.
pub const Domain_ID: &str = "Maintain.SourceInventory";

/// Derivation version; bump when rows or the snapshot can change.
pub const Domain_Version: &str = "source-inventory/1";

/// Provenance producer stamped on rows and certificates.
pub const Producer: &str = "Maintain SourceInventory";

/// Exact catalog command that regenerates and publishes the inventory.
pub const Regen_Command: &str = "cargo run -q -p Maintain -- SourceInventory";

/// Derived redb output selector declared in the generation ledger.
pub const Output_Selector: &str = "Target/Knowledge.redb#DerivedSourceInventory";

/// Generation-ledger schema tag.
pub const Schema: &str = "Land.SourceInventory/1";

/// First-party roots scanned by this derivation.
pub const Input_Roots: &[&str] = &["Element", "Substrate", "TelemetryStack"];

/// Typed input of the SourceInventory derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
	/// Land repository root.
	pub Root: PathBuf,
}

impl Input {
	/// Create the input for one Land root.
	pub fn New(Root: impl Into<PathBuf>) -> Self {
		Input { Root: Root.into() }
	}
}

/// Typed output of the SourceInventory derivation.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	/// Derived inventory snapshot.
	pub Snapshot: Snapshot::Struct,

	/// Canonical `Hosted::Digest::Rows` digest of the projected derived rows.
	pub Digest: String,

	/// Number of derived file rows.
	pub Files: usize,

	/// Number of derived module rows.
	pub Modules: usize,

	/// Number of derived declaration rows.
	pub Declarations: usize,

	/// Number of derived test rows.
	pub Tests: usize,

	/// Number of derived item rows.
	#[serde(default)]
	pub Items: usize,

	/// Number of derived import rows.
	#[serde(default)]
	pub Imports: usize,

	/// Number of derived export rows.
	#[serde(default)]
	pub Exports: usize,

	/// Number of derived crate owner rows.
	#[serde(default)]
	pub Crates: usize,

	/// Number of derived Cargo feature rows.
	#[serde(default)]
	pub Features: usize,

	/// Number of derived Cargo target rows.
	#[serde(default)]
	pub Targets: usize,

	/// Number of derived typed fact rows.
	#[serde(default)]
	pub Facts: usize,
}

/// The SourceInventory derivation domain registered with `Hosted::Derivation`.
pub struct Domain;

impl Hosted::Derivation::Domain for Domain {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = Domain_ID;

	const VERSION: &'static str = Domain_Version;

	fn Fingerprint(
		Input: &Self::Input,
	) -> Result<Hosted::Derivation::Fingerprint, Error> {
		let Snapshot = Cache::Incremental(&Input.Root).map_err(|Why| {
			Error::Input(Self::ID, Why)
		})?;

		let mut Fp = Hosted::Derivation::Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Fp.Usize(Snapshot.Files.len());

		for File in &Snapshot.Files {
			Fp.Text(&File.Path);
			Fp.Text(&File.Digest);
			Fp.Text(File.Language.As_Str());
			Fp.Text(File.Origin.As_Str());
		}

		Fp.Usize(Snapshot.Modules.len());

		for Module in &Snapshot.Modules {
			Fp.Text(&Module.Path);
			Fp.Text(&Module.ParentModule);
			Fp.Text(&Module.Name);
			Fp.Text(&Module.ModulePath);
			Fp.Bool(Module.Inline);
			if let Some(Target) = &Module.Target {
				Fp.Text(Target);
			}
			Fp.U64(Module.Line);
		}

		Fp.Usize(Snapshot.Declarations.len());

		for Declaration in &Snapshot.Declarations {
			Fp.Text(&Declaration.TypeID);
			Fp.Text(&Declaration.Path);
			Fp.Text(&Declaration.Digest);
			Fp.Text(Declaration.Declaration.As_Str());
			Fp.Text(Declaration.Origin.As_Str());
			Fp.U64(Declaration.Line);
		}

		Fp.Usize(Snapshot.Tests.len());

		for Test in &Snapshot.Tests {
			Fp.Text(&Test.Path);
			Fp.Text(&Test.ModulePath);
			Fp.Text(&Test.Name);
			Fp.Text(Test.TestKind.As_Str());
			Fp.U64(Test.Line);
			Fp.Text(&Test.Digest);
		}

		Fp.Usize(Snapshot.Items.len());

		for Item in &Snapshot.Items {
			Fp.Text(&Item.TypeID);
			Fp.Text(&Item.Path);
			Fp.Text(&Item.Digest);
			Fp.Text(Item.Item.As_Str());
			Fp.Text(Item.Origin.As_Str());
			Fp.U64(Item.Line);
		}

		Fp.Usize(Snapshot.Imports.len());

		for Import in &Snapshot.Imports {
			Fp.Text(&Import.Path);
			Fp.Text(&Import.Crate);
			Fp.Text(&Import.Module);
			Fp.Text(&Import.Name);
			Fp.Text(&Import.Source);
			Fp.Text(Import.Language.As_Str());
			Fp.Text(Import.Origin.As_Str());
			Fp.U64(Import.Line);
			Fp.Text(&Import.Digest);
		}

		Fp.Usize(Snapshot.Exports.len());

		for Export in &Snapshot.Exports {
			Fp.Text(&Export.Path);
			Fp.Text(&Export.Crate);
			Fp.Text(&Export.Module);
			Fp.Text(&Export.Name);
			Fp.Text(&Export.Source);
			Fp.Text(Export.Language.As_Str());
			Fp.Text(Export.Origin.As_Str());
			Fp.U64(Export.Line);
			Fp.Text(&Export.Digest);
		}

		Fp.Usize(Snapshot.Crates.len());

		for Crate in &Snapshot.Crates {
			Fp.Text(&Crate.Name);
			Fp.Text(&Crate.Dir);
			Fp.Text(&Crate.SourceRoot);
			Fp.Bool(Crate.Lib.is_some());
			if let Some(Lib) = &Crate.Lib {
				Fp.Text(Lib);
			}
		}

		Fp.Usize(Snapshot.Features.len());

		for Feature in &Snapshot.Features {
			Fp.Text(&Feature.Crate);
			Fp.Text(&Feature.Name);
			Fp.Bool(Feature.Default);
		}

		Fp.Usize(Snapshot.Targets.len());

		for Target in &Snapshot.Targets {
			Fp.Text(&Target.Crate);
			Fp.Text(&Target.Name);
			Fp.Text(Target.Kind.As_Str());
			Fp.Text(&Target.Path);
		}

		Fp.Usize(Snapshot.Facts.len());

		for Fact in &Snapshot.Facts {
			Fp.Text(Fact.Family.As_Str());
			Fp.Text(&Fact.Owner);
			Fp.Text(&Fact.Attribute);
			Fp.Text(&Fact.Value);
			Fp.Text(&Fact.Path);
			Fp.Text(&Fact.Crate);
			Fp.Text(&Fact.Module);
			Fp.Text(Fact.Origin.As_Str());
			Fp.Text(Fact.Language.As_Str());
			Fp.U64(Fact.Line);
			Fp.Text(&Fact.Digest);
			Fp.Bool(Fact.Flag);
		}

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		_Context: &Hosted::Derivation::Context<'_>,
	) -> Result<Self::Output, Error> {
		let Snapshot = Cache::Incremental(&Input.Root).map_err(|Why| {
			Error::Fn(Self::ID, Why)
		})?;

		let Rows = Store::Derived::SourceInventory::Rows(&Snapshot, "");

		let Digest = Store::Derived::SourceInventory::Rows_Digest(&Rows)
			.map_err(|Why| Error::Fn(Self::ID, Why))?;

		let Files = Snapshot.Files.len();

		let Modules = Snapshot.Modules.len();

		let Declarations = Snapshot.Declarations.len();

		let Tests = Snapshot.Tests.len();

		let Items = Snapshot.Items.len();

		let Imports = Snapshot.Imports.len();

		let Exports = Snapshot.Exports.len();

		let Crates = Snapshot.Crates.len();

		let Features = Snapshot.Features.len();

		let Targets = Snapshot.Targets.len();

		let Facts = Snapshot.Facts.len();

		Ok(Output {
			Snapshot,
			Digest,
			Files,
			Modules,
			Declarations,
			Tests,
			Items,
			Imports,
			Exports,
			Crates,
			Features,
			Targets,
			Facts,
		})
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Provenance(
		_Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		Certificate.Generator = Producer.to_string();

		Certificate.Regen = Regen_Command.to_string();

		Certificate.Policy = String::from("Mixed");

		Certificate.Metadata.insert(
			String::from("Digest"),
			serde_json::json!(&Output.Digest),
		);

		Certificate.Metadata.insert(
			String::from("Files"),
			serde_json::json!(Output.Files),
		);

		Certificate.Metadata.insert(
			String::from("Modules"),
			serde_json::json!(Output.Modules),
		);

		Certificate.Metadata.insert(
			String::from("Declarations"),
			serde_json::json!(Output.Declarations),
		);

		Certificate.Metadata.insert(
			String::from("Tests"),
			serde_json::json!(Output.Tests),
		);

		Certificate.Metadata.insert(
			String::from("Items"),
			serde_json::json!(Output.Items),
		);

		Certificate.Metadata.insert(
			String::from("Imports"),
			serde_json::json!(Output.Imports),
		);

		Certificate.Metadata.insert(
			String::from("Exports"),
			serde_json::json!(Output.Exports),
		);

		Certificate.Metadata.insert(
			String::from("Crates"),
			serde_json::json!(Output.Crates),
		);

		Certificate.Metadata.insert(
			String::from("Features"),
			serde_json::json!(Output.Features),
		);

		Certificate.Metadata.insert(
			String::from("Targets"),
			serde_json::json!(Output.Targets),
		);

		Certificate.Metadata.insert(
			String::from("Facts"),
			serde_json::json!(Output.Facts),
		);
	}
}

/// Derive one source-inventory snapshot through the process-global incremental
/// parse cache (unchanged file parses are reused by content digest).
pub fn Derive_Snapshot(Root: &Path) -> Result<Snapshot::Struct, String> {
	Cache::Incremental(Root)
}

/// Derive one fresh source-inventory snapshot without reusing cached parses.
pub fn Derive_Snapshot_Uncached(Root: &Path) -> Result<Snapshot::Struct, String> {
	Scan::Snapshot(Root)
}

/// Derive one source-inventory snapshot reusing unchanged parses from one
/// explicit cache state.
pub fn Derive_Snapshot_Cached(
	Root: &Path,

	State: &mut Cache::State,
) -> Result<Snapshot::Struct, String> {
	Scan::Snapshot_Cached(Root, State)
}

/// Store path below `Root` that owns the derived redb tables.
pub fn Store_Path(Root: &Path) -> PathBuf {
	Root.join(Common::Profile::Layout::Build::StoreFile::Const)
}

/// Publish one derived snapshot into the single `SourceInventory` derived kind.
pub fn Publish_Snapshot(
	Root: &Path,

	Snapshot: &Snapshot::Struct,
) -> Result<usize, String> {
	Store::Derived::SourceInventory::Publish(&Store_Path(Root), Snapshot)
}

/// Derive and publish the source inventory in one call.
pub fn Publish(Root: &Path) -> Result<usize, String> {
	let Snapshot = Cache::Incremental(Root)?;

	Publish_Snapshot(Root, &Snapshot)
}

/// Compare one freshly derived snapshot against the published redb rows/metadata.
pub fn Check_Published(
	Root: &Path,

	Snapshot: &Snapshot::Struct,
) -> Result<(), String> {
	Store::Derived::SourceInventory::Check(&Store_Path(Root), Snapshot)
}

/// Derive and compare the fresh inventory against the published redb rows/metadata.
pub fn Check(Root: &Path) -> Result<(), String> {
	let Snapshot = Cache::Incremental(Root)?;

	Check_Published(Root, &Snapshot)
}

use std::path::{Path, PathBuf};

use Common::Ontology::Migration::Inventory::Snapshot;
use Hosted::Derivation::Error;
