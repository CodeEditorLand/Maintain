//! # Facts::Check: read-only freshness of the generated Rest fact tree
//!
//! ## Contract
//!
//! - `Fn(Root, Deep) -> Report`: runs `Hosted::FactSnapshot::Check` over
//!   `Element/Rest/Generated/Fact` with the upstream source resolver rooted at
//!   `Dependency/Microsoft/Dependency/Editor/src`; `Deep` adds `schemas` to the
//!   per-row source digest check.
//! - `Report::Summary()`: one bounded line naming the problem count and the
//!   first problems, for error messages and gate rows.
//! - `Invalidate()`: drop the process-local memo so the next call re-reads the
//!   manifest and re-hashes sources.
//! - `MUST` be read-only: no write, rename or delete.
//!
//! ## Limits
//!
//! - The memo is keyed by the raw manifest bytes and the `Deep` flag; an
//!   in-process source edit that leaves the manifest untouched is only seen
//!   after `Invalidate()`. CLI invocations are one-shot, so this is a
//!   long-lived-process caveat.
//! - Per-row verification reads every row-bearing table and hashes each
//!   distinct upstream module once; the deep check parses the large
//!   `schemas.json` and is reserved for the validator.

use std::{
	path::{Path, PathBuf},
	sync::Mutex,
};

use Hosted::FactSnapshot::{Freshness, Problem, Sources};

/// One freshness report.
#[derive(Clone, Debug)]
pub struct Report {
	/// True exactly when no problem was found.
	pub Fresh:bool,

	/// Every problem found.
	pub Problems:Vec<Problem>,

	/// Table digests checked.
	pub Tables:usize,

	/// Source rows checked.
	pub Rows:usize,

	/// Distinct upstream files hashed.
	pub Files:usize,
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

		let Shown:Vec<String> = self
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

static CACHE:Mutex<Option<(String, Report)>> = Mutex::new(None);

/// Drop the process-local freshness memo.
pub fn Invalidate() {
	let mut Cache = CACHE.lock().unwrap_or_else(|Each| Each.into_inner());

	*Cache = None;
}

/// Resolve a row `Module` to the current upstream source file.
fn Resolve(Source:&Path, Module:&str) -> Option<PathBuf> {
	let Candidate = Source.join(Module);

	match Candidate.is_file() {
		true => Some(Candidate),

		false => None,
	}
}

/// Digest one upstream source file.
fn Digest(Path:&Path) -> Result<String, String> {
	Hosted::Digest::File::Fn(Path)
}

/// Read-only freshness check of the generated fact tree.
pub fn Fn(Root:&Path, Deep:bool) -> Report {
	let Directory = Root.join(crate::Facts::Directory);

	let Key =
		match std::fs::read(Directory.join(Hosted::FactSnapshot::File_Name)) {
			Ok(Bytes) => {
				format!(
					"{}|{}",
					Hosted::Digest::Bytes::Fn(&Bytes),
					match Deep {
						true => "deep",

						false => "shallow",
					}
				)
			},

			// No manifest: never memoize; the report names the missing
			// manifest.
			Err(_) => String::new(),
		};

	if !Key.is_empty() {
		let Cache = CACHE.lock().unwrap_or_else(|Each| Each.into_inner());

		if let Some((Cached_Key, Cached)) = Cache.as_ref() {
			if Cached_Key == &Key {
				return Report {
					Fresh:Cached.Fresh,

					Problems:Cached.Problems.clone(),

					Tables:Cached.Tables,

					Rows:Cached.Rows,

					Files:Cached.Files,
				};
			}
		}
	}

	let Source = Root.join(crate::Facts::Source_Root);

	let Tables:Vec<&str> = match Deep {
		true => {
			crate::Facts::Source_Tables
				.iter()
				.chain(crate::Facts::Deep_Tables.iter())
				.copied()
				.collect()
		},

		false => crate::Facts::Source_Tables.to_vec(),
	};

	let Resolve_Fn = |Module:&str| Resolve(&Source, Module);

	let Digest_Fn = |Path:&Path| Digest(Path);

	let Sources =
		Sources { Tables:&Tables, Resolve:&Resolve_Fn, Digest:&Digest_Fn };

	let Freshness:Freshness =
		Hosted::FactSnapshot::Check(&Directory, Root, &Sources);

	let Report = Report {
		Fresh:Freshness.Fresh,

		Problems:Freshness.Problems,

		Tables:Freshness.Tables,

		Rows:Freshness.Rows,

		Files:Freshness.Files,
	};

	if !Key.is_empty() {
		let mut Cache = CACHE.lock().unwrap_or_else(|Each| Each.into_inner());

		*Cache = Some((
			Key,
			Report {
				Fresh:Report.Fresh,
				Problems:Report.Problems.clone(),
				Tables:Report.Tables,
				Rows:Report.Rows,
				Files:Report.Files,
			},
		));
	}

	Report
}
