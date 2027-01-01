//! # Facts::Check: read-only freshness of the Rest fact tree and store rows
//!
//! ## Contract
//!
//! - `Fn(Root, Deep) -> Report`: runs `Hosted::FactSnapshot::Check_Manifest`
//!   over the typed `Store::Upstream::FactSnapshot` row (schema, upstream
//!   identity and side-pass input digests) with the upstream source resolver
//!   rooted at `Dependency/Microsoft/Dependency/Editor/src`. The scanned
//!   row-bearing tables live as typed rows in `Target/Knowledge.redb`; their
//!   per-row `SourceSHA256` is verified through the typed `Store` readers
//!   (`Verify_Store_Sources`) and every scanned table's canonical digest is
//!   compared with the digests sealed in the store metadata by `Rest Fact`
//!   (`Verify_Store_Digests`). `Deep` adds the large `schemas` table to the
//!   per-row source digest check. Production `Manifest.Tables` is empty and
//!   `Sources.Tables` is empty here, so `Verify_Tables`/`Verify_Sources` are
//!   no-ops; the store checks are authoritative.
//! - `Report::Summary()`: one bounded line naming the problem count and the
//!   first problems, for error messages and gate rows.
//! - `Invalidate()`: drop the process-local memo so the next call re-reads the
//!   manifest and re-hashes sources.
//! - `Store_Digest(Root)`: semantic digest of the store state the check reads:
//!   the sealed canonical digest of every declared family table
//!   (`Metadata/<Projection>/digest`) plus the sealed
//!   `Metadata/Rest.Fact/StoreTables` metadata bytes, read through one
//!   read-only snapshot; `absent` when the store is missing and `unreadable`
//!   when it is not a readable store. Never file size or modification time.
//! - `MUST` be read-only: no write, rename or delete.
//!
//! ## Limits
//!
//! - The memo is keyed by `Store_Digest(Root)` and the `Deep` flag; an
//!   in-process source edit that leaves the store and its sealed digests
//!   untouched is only seen after `Invalidate()`. CLI invocations are one-shot,
//!   so this is a long-lived-process caveat.
//! - Per-row verification reads every row-bearing table from redb and hashes
//!   each distinct upstream module once (concurrently through the shared Hosted
//!   Rayon pool on native targets, wasm sequential) in first-appearance order
//!   so reported problems stay deterministic; the deep check reads the large
//!   `schemas` table and is reserved for the validator.

use std::{
	path::{Path, PathBuf},
	sync::Mutex,
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Hosted::FactSnapshot::{Freshness, Problem, Sources};

/// One freshness report.
#[derive(Clone, Debug)]
pub struct Report {
	/// True exactly when no problem was found.
	pub Fresh: bool,

	/// Every problem found.
	pub Problems: Vec<Problem>,

	/// Table digests checked.
	pub Tables: usize,

	/// Source rows checked.
	pub Rows: usize,

	/// Distinct upstream files hashed.
	pub Files: usize,
}

impl Report {
	/// One bounded line naming the problem count and the first problems.
	pub fn Summary(&self) -> String {
		if self.Fresh {
			return format!(
				"fresh ({} tables, {} source rows, {} files)",
				self.Tables, self.Rows, self.Files
			);
		}

		let Shown: Vec<String> = self
			.Problems
			.iter()
			.take(8)
			.map(|Each| format!("[{}] {}", Each.Code, Each.Detail))
			.collect();

		let More = match self.Problems.len() > Shown.len() {
			true => format!(" (+{} more)", self.Problems.len() - Shown.len()),

			false => String::new(),
		};

		format!(
			"stale: {} problem(s): {}{}",
			self.Problems.len(),
			Shown.join("; "),
			More
		)
	}
}

static CACHE: Mutex<Option<(String, Report)>> = Mutex::new(None);

/// Drop the process-local freshness memo.
pub fn Invalidate() {
	let mut Cache = CACHE.lock().unwrap_or_else(|Each| Each.into_inner());

	*Cache = None;
}

/// Resolve a row `Module` to the current upstream source file.
fn Resolve(Source: &Path, Module: &str) -> Option<PathBuf> {
	let Candidate = Source.join(Module);

	match Candidate.is_file() {
		true => Some(Candidate),

		false => None,
	}
}

/// Digest one upstream source file.
fn Digest(Path: &Path) -> Result<String, String> {
	Hosted::Digest::File::Fn(Path)
}

/// Check every row's `SourceSHA256` in the store-backed row-bearing tables
/// against the current upstream source file. Returns `(problems, rows, files)`.
fn Verify_Store_Sources(
	Store: &Path,

	Source: &Path,

	Deep: bool,
) -> (Vec<Problem>, usize, usize) {
	let mut Problems: Vec<Problem> = Vec::new();

	let mut Tables: Vec<(&str, Vec<(String, Option<String>)>)> = Vec::new();

	macro_rules! Load {
		($Name:expr, $Read:expr) => {
			match $Read {
				Ok(Rows) => {
					let Pairs: Vec<(String, Option<String>)> = Rows
						.into_iter()
						.map(|Each| (Each.Module, Each.SourceSHA256))
						.collect();

					Tables.push(($Name, Pairs));
				},

				Err(Why) => {
					Problems.push(Problem::New(
						"store-table",
						format!("{}: {Why}", $Name),
					));
				},
			}
		};
	}

	for Name in crate::Facts::Source_Tables
		.iter()
		.chain(crate::Facts::Deep_Tables.iter().filter(|_| Deep))
	{
		match *Name {
			"services" => {
				Load!("services", Store::Contract::Service::Read(Store))
			},

			"commands" => {
				Load!("commands", Store::Contract::Command::Read(Store))
			},

			"channels" => {
				Load!("channels", Store::Contract::Channel::Read(Store))
			},

			"conditions" => {
				Load!("conditions", Store::Contract::Condition::Read(Store))
			},

			"proxies" => {
				Load!("proxies", Store::Contract::Proxy::Read(Store))
			},

			"schemas" => {
				Load!("schemas", Store::Contract::Schema::Read(Store))
			},

			Other => {
				Problems.push(Problem::New(
					"store-table",
					format!("{Other}: unknown store-backed fact table"),
				))
			},
		}
	}

	// Every distinct upstream module referenced by a recorded SourceSHA256 is
	// resolved and hashed once; native targets hash the modules concurrently on
	// the shared Hosted Rayon pool and the wasm fallback keeps the sequential
	// loop. The row loops below read the prefilled Cache in table/row order, so
	// problems, counts and per-table dedup keys are identical to the sequential
	// pass.
	let mut Unique: Vec<String> = Vec::new();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for (_, Rows) in &Tables {
		for (Module, Recorded) in Rows {
			if Recorded.is_some()
				&& !Module.is_empty()
				&& Seen.insert(Module.clone())
			{
				Unique.push(Module.clone());
			}
		}
	}

	let Digest_Module = |Module: &String| -> Option<String> {
		match Resolve(Source, Module) {
			Some(Path) => {
				match Digest(&Path) {
					Ok(Text) => Some(Text.to_ascii_lowercase()),

					Err(_) => None,
				}
			},

			None => None,
		}
	};

	#[cfg(not(target_family = "wasm"))]
	let Digests: Vec<Option<String>> =
		Hosted::Execution::Rayon::Map(&Unique, |Module| Digest_Module(Module));

	#[cfg(target_family = "wasm")]
	let Digests: Vec<Option<String>> =
		Unique.iter().map(|Module| Digest_Module(Module)).collect();

	let mut Cache: BBTreeMap<String, Option<String>> = BBTreeMap::new();

	for (Module, Value) in Unique.into_iter().zip(Digests.into_iter()) {
		Cache.insert(Module, Value);
	}

	let mut Rows_Checked = 0usize;

	for (Name, Rows) in &Tables {
		let mut Reported: BBTreeSet<String> = BBTreeSet::new();

		for (Module, Recorded) in Rows {
			let Some(Recorded) = Recorded.as_deref() else {
				continue;
			};

			Rows_Checked += 1;

			if Module.is_empty() {
				Problems.push(Problem::New(
					"source-module-missing",
					format!("{Name}: a row with SourceSHA256 has no Module"),
				));

				continue;
			}

			match match Cache.get(Module.as_str()) {
				Some(Value) => Value.clone(),

				None => {
					let Value = match Resolve(Source, Module) {
						Some(Path) => {
							match Digest(&Path) {
								Ok(Text) => Some(Text.to_ascii_lowercase()),

								Err(_) => None,
							}
						},

						None => None,
					};

					Cache.insert(Module.clone(), Value.clone());

					Value
				},
			} {
				None => {
					if Reported.insert(format!("missing:{Module}")) {
						Problems.push(Problem::New(
							"source-missing",
							format!("{Name}: {Module} is missing"),
						));
					}
				},

				Some(Actual) => {
					if !Actual.eq_ignore_ascii_case(Recorded) {
						if Reported.insert(format!("digest:{Module}")) {
							Problems.push(Problem::New(
								"source-digest",
								format!(
									"{Name}: {Module} recorded={Recorded} actual={Actual}"
								),
							));
						}
					}
				},
			}
		}
	}

	(
		Problems,
		Rows_Checked,
		Cache.values().filter(|Each| Each.is_some()).count(),
	)
}

/// Compare every store-backed scanned table's canonical digest with the
/// digests sealed in the store metadata by `Rest Fact`.
fn Verify_Store_Digests(Store: &Path) -> Vec<Problem> {
	let Key = "Metadata/Rest.Fact/StoreTables";

	let mut Problems: Vec<Problem> = Vec::new();

	let Expected =
		match Store::Foundation::Family::Read_Metadata::Fn(Store, Key) {
			Ok(Some(Bytes)) => {
				match Store::Foundation::Metadata::Decode(&Bytes) {
					Ok(Value) => Value,

					Err(Why) => {
						Problems.push(Problem::New(
							"store-table-manifest",
							format!("{Key}: {Why}"),
						));

						return Problems;
					},
				}
			},

			Ok(None) => {
				Problems.push(Problem::New(
					"store-table-manifest",
					format!("{Key}: missing; run Rest Fact"),
				));

				return Problems;
			},

			Err(Why) => {
				Problems.push(Problem::New(
					"store-table-manifest",
					format!("{Key}: {Why}"),
				));

				return Problems;
			},
		};

	let Store_Snapshot = match Store::Foundation::Family::Snapshot::Fn(Store) {
		Ok(Snapshot) => Snapshot,

		Err(Why) => {
			Problems.push(Problem::New(
				"store-table-digest",
				format!("store snapshot: {Why}"),
			));

			return Problems;
		},
	};

	for Family in [
		"Service",
		"Consumer",
		"Channel",
		"Schema",
		"Proxy",
		"Condition",
		"Command",
		"Keybinding",
		"ExtensionPoint",
		"Menu",
		"StateFamily",
		"Event",
		"Surface",
		"Mined",
	] {
		let Recorded = Expected
			.get(Family)
			.and_then(serde_json::Value::as_str)
			.unwrap_or("");

		match Store_Snapshot.Digest(Family) {
			Ok(Actual) => {
				if !Actual.eq_ignore_ascii_case(Recorded) {
					Problems.push(Problem::New(
						"store-table-digest",
						format!("{Family}: sealed={Recorded} actual={Actual}"),
					));
				}
			},

			Err(Why) => {
				Problems.push(Problem::New(
					"store-table-digest",
					format!("{Family}: {Why}"),
				));
			},
		}
	}

	Problems
}

/// Semantic digest of the store state the freshness check reads: the sealed
/// canonical digest of every declared family table plus the sealed Rest Fact
/// store-table metadata, through one read-only snapshot; never file size or
/// modification time.
pub fn Store_Digest(Root: &Path) -> String {
	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if !Store.is_file() {
		return String::from("absent");
	}

	let Ok(Snapshot) = Store::Foundation::Family::Snapshot::Fn(&Store) else {
		return String::from("unreadable");
	};

	let mut Parts: Vec<String> = Vec::new();

	for One in Store::Foundation::Family::All::Fn() {
		let Some(Projection) = One.Projection() else {
			continue;
		};

		let Digest = Snapshot
			.Stored_Digest(&Projection)
			.ok()
			.flatten()
			.unwrap_or_default();

		Parts.push(format!("{Projection}\t{Digest}"));
	}

	if let Ok(Some(Bytes)) = Store::Foundation::Family::Read_Metadata::Fn(
		&Store,
		"Metadata/Rest.Fact/StoreTables",
	) {
		Parts.push(format!(
			"StoreTables\t{}",
			Hosted::Digest::Bytes::Fn(&Bytes)
		));
	}

	Parts.sort();

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

/// Read-only freshness check of the generated fact tree.
pub fn Fn(Root: &Path, Deep: bool) -> Report {
	let Directory = Root.join(crate::Facts::Directory);

	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Store_Key = Store_Digest(Root);

	// The semantic store key covers the typed snapshot row, the sealed family
	// digests and the sealed Rest Fact table metadata the check reads.
	let Key = format!(
		"{}|{Store_Key}",
		match Deep {
			true => "deep",

			false => "shallow",
		}
	);

	if !Key.is_empty() {
		if let Some((Cached_Key, Cached)) =
			CACHE.lock().unwrap_or_else(|Each| Each.into_inner()).as_ref()
		{
			if Cached_Key == &Key {
				return Report {
					Fresh: Cached.Fresh,

					Problems: Cached.Problems.clone(),

					Tables: Cached.Tables,

					Rows: Cached.Rows,

					Files: Cached.Files,
				};
			}
		}
	}

	let Source = Root.join(crate::Facts::Source_Root);

	let Resolve_Fn = |Module: &str| Resolve(&Source, Module);

	let Digest_Fn = |Path: &Path| Digest(Path);

	let Sources =
		Sources { Tables: &[], Resolve: &Resolve_Fn, Digest: &Digest_Fn };

	let Freshness: Freshness =
		match Store::Upstream::FactSnapshot::Read_Manifest(&Store) {
			Ok(Manifest) => {
				Hosted::FactSnapshot::Check_Manifest(
					&Manifest, &Directory, Root, &Sources,
				)
			},

			Err(Why) => {
				Freshness {
					Fresh: false,

					Problems: vec![Problem::New("manifest", Why)],

					Manifest: None,

					Tables: 0,

					Rows: 0,

					Files: 0,
				}
			},
		};

	let (Store_Problems, Store_Rows, Store_Files) =
		Verify_Store_Sources(&Store, &Source, Deep);

	let mut Problems = Freshness.Problems;

	Problems.extend(Store_Problems);

	if Store.is_file() {
		Problems.extend(Verify_Store_Digests(&Store));
	}

	let Report = Report {
		Fresh: Problems.is_empty(),

		Problems,

		Tables: Freshness.Tables,

		Rows: Freshness.Rows + Store_Rows,

		Files: Freshness.Files + Store_Files,
	};

	if !Key.is_empty() {
		let mut Cache = CACHE.lock().unwrap_or_else(|Each| Each.into_inner());

		*Cache = Some((
			Key,
			Report {
				Fresh: Report.Fresh,
				Problems: Report.Problems.clone(),
				Tables: Report.Tables,
				Rows: Report.Rows,
				Files: Report.Files,
			},
		));
	}

	Report
}
