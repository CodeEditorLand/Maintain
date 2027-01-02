//! # Derivation::SourceInventory::Cache: content-addressed incremental parse cache
//!
//! ## Contract
//!
//! - `Request` keys one parsed source file by root, path, content digest, crate,
//!   module path, origin and the digest of the scanned file set; `Facts` carries
//!   the parsed row families of one file.
//! - `Take(State, Request)` reuses a cached parse only when every key field
//!   matches; a changed content digest or file-set digest returns `None` and the
//!   caller reparses, so a stale parse is never reused. `Put` stores or replaces
//!   the entry for the path and counts the parse.
//! - `Incremental(Root)` runs `Scan::Snapshot_Cached` under one process-global
//!   `Mutex<State>` so repeated derivations and validators in one process reuse
//!   unchanged file parses; `State` counts `Reused` and `Parsed` files. The
//!   cache is in-memory only and never persisted.
//!
//! ## Limits
//!
//! - Parse-result caching only; file walking, digesting and snapshot assembly
//!   stay in `Scan` and `Finalize`.

/// One parse-cache key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
	/// Root path text the request was derived under.
	pub Root: String,

	/// Root-relative source file path.
	pub Path: String,

	/// SHA-256 content digest of the file.
	pub Digest: String,

	/// Owning crate name.
	pub Crate: String,

	/// Module path inside the owning crate.
	pub Module_Path: String,

	/// Declaration origin classification.
	pub Origin: DeclarationOrigin::Enum,

	/// Digest of the scanned file path set used for module target resolution.
	pub Known_Files_Digest: String,
}

/// Parsed row families of one source file.
#[derive(Debug, Clone, Default)]
pub struct Facts {
	/// Parsed module declarations.
	pub Modules: Vec<ModuleRow::Struct>,

	/// Parsed declarations.
	pub Declarations: Vec<DeclarationRow::Struct>,

	/// Parsed tests.
	pub Tests: Vec<TestRow::Struct>,

	/// Parsed item declarations.
	pub Items: Vec<ItemRow::Struct>,

	/// Parsed imports.
	pub Imports: Vec<ImportRow::Struct>,

	/// Parsed exports.
	pub Exports: Vec<ExportRow::Struct>,

	/// Extracted typed facts (signatures, routes, IPC wires, schemas, feature gates).
	pub Facts: Vec<FactRow::Struct>,
}

struct Entry {
	Request: Request,
	Facts: Facts,
}

/// In-memory content-addressed parse cache with reuse counters.
#[derive(Default)]
pub struct State {
	Entries: BBTreeMap<String, Entry>,

	/// Number of files reused from the cache in the latest scan.
	pub Reused: usize,

	/// Number of files parsed and stored in the latest scan.
	pub Parsed: usize,
}

/// Empty parse cache.
pub fn New() -> State {
	State::default()
}

/// Reuse one cached file parse only for an identical key.
pub fn Take(State: &mut State, Request: &Request) -> Option<Facts> {
	let Entry = State.Entries.get(&Request.Path)?;

	if &Entry.Request != Request {
		return None;
	}

	Some(Entry.Facts.clone())
}

/// Store one parsed file under its path with a fresh key.
pub fn Put(State: &mut State, Request: Request, Facts: Facts) {
	State.Entries.insert(Request.Path.clone(), Entry { Request, Facts });
}

/// Number of cached file entries.
pub fn Len(State: &State) -> usize {
	State.Entries.len()
}

/// Reset the reuse and parse counters of one cache state.
pub fn Reset_Counts(State: &mut State) {
	State.Reused = 0;

	State.Parsed = 0;
}

/// Derive one snapshot with the process-global incremental parse cache.
pub fn Incremental(Root: &Path) -> Result<Snapshot::Struct, String> {
	static INCREMENTAL: OnceLock<Mutex<State>> = OnceLock::new();

	let Keep = INCREMENTAL.get_or_init(|| Mutex::new(New()));

	let mut Guard = Keep.lock().unwrap_or_else(|Each| Each.into_inner());

	super::Scan::Snapshot_Cached(Root, &mut Guard)
}

use std::path::Path;
use std::sync::{Mutex, OnceLock};

use bbtree::unsync::BBTreeMap;

use Common::Ontology::Migration::Entry::DeclarationOrigin;
use Common::Ontology::Migration::Inventory::{
	DeclarationRow,
	ExportRow,
	FactRow,
	ImportRow,
	ItemRow,
	ModuleRow,
	Snapshot,
	TestRow,
};
