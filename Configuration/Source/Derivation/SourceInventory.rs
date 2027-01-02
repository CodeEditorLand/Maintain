//! # Derivation::SourceInventory: the canonical first-party source-inventory derivation
//!
//! ## Contract
//!
//! - `Domain` implements `Hosted::Derivation::Domain` id `Maintain.SourceInventory`
//!   version `source-inventory/1`: it walks every first-party `.rs`/`.ts` file
//!   under `Element`, `Substrate` and `TelemetryStack` through
//!   `Hosted::Scan`, parses Rust through `syn::parse_file` plus the typed
//!   declaration-macro contract table and TypeScript through
//!   `Syntactic::TypeScript::Parse::File::Fn` plus OXC traversal, and returns one
//!   Carrier `Ontology::Migration::Inventory::Snapshot` with deterministic file,
//!   module, declaration and test rows.
//! - `Output` carries the snapshot, its canonical `Hosted::Digest::Rows` digest
//!   and the four row counts; `Encode`/`Decode` persist the typed output for the
//!   shared derivation cache and no generated Rust/TS data shard is emitted.
//! - `Publish(Root)` derives one snapshot and publishes the single compact
//!   `SourceInventory` derived kind (`DerivedSourceInventory` table) through
//!   `Store::Derived::SourceInventory::Publish`. `Check(Root)` re-derives and
//!   compares the fresh count/digest against the published redb rows/metadata,
//!   failing closed on missing, stale or tampered publication.
//! - `Regen_Command` is `cargo run -q -p Maintain -- SourceInventory` (the CLI
//!   verb and `Derivations Emit|Check --Only Maintain.SourceInventory` reach the
//!   same catalog row).
//!
//! ## Limits
//!
//! - Derive is pure and writes nothing; publication lives in `Publish`/the
//!   catalog Emit behavior and freshness comparison in `Check`.

pub mod Crates;

pub mod Finalize;

pub mod Paths;

pub mod Rust;

pub mod Scan;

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
		let Snapshot = Scan::Snapshot(&Input.Root).map_err(|Why| {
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

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		_Context: &Hosted::Derivation::Context<'_>,
	) -> Result<Self::Output, Error> {
		let Snapshot = Scan::Snapshot(&Input.Root).map_err(|Why| {
			Error::Fn(Self::ID, Why)
		})?;

		let Rows = Store::Derived::SourceInventory::Rows(&Snapshot, "");

		let Digest = Store::Derived::SourceInventory::Rows_Digest(&Rows)
			.map_err(|Why| Error::Fn(Self::ID, Why))?;

		let Files = Snapshot.Files.len();

		let Modules = Snapshot.Modules.len();

		let Declarations = Snapshot.Declarations.len();

		let Tests = Snapshot.Tests.len();

		Ok(Output { Snapshot, Digest, Files, Modules, Declarations, Tests })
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
	}
}

/// Derive one fresh source-inventory snapshot.
pub fn Derive_Snapshot(Root: &Path) -> Result<Snapshot::Struct, String> {
	Scan::Snapshot(Root)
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
	let Snapshot = Scan::Snapshot(Root)?;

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
	let Snapshot = Scan::Snapshot(Root)?;

	Check_Published(Root, &Snapshot)
}

use std::path::{Path, PathBuf};

use Carrier::Ontology::Migration::Inventory::Snapshot;
use Hosted::Derivation::Error;
