//! # Codegen::Generator::DirectoryFence::Render: render one directory fence projection
//!
//! ## Contract
//!
//! - `Fn(Target:&Target::Struct) -> String`: render one fence file from the
//!   union of the four shared `Runtime::Walk::Skip` `Const` lists, sorted and
//!   deduplicated, as a `Const:&[&str]` table (plus `Fn(Name) -> bool` when the
//!   target requests the wrapper).
//! - `MUST` read only the shared `Runtime::Walk::Skip` lists (mechanism: four
//!   `chain` calls over the shared `Const`s).
//! - Deterministic: the same shared lists yield identical text; no timestamps.
//!
//! ## Limits
//!
//! - Does not write or compare the file; `Fn::Fn` owns that through
//!   `Codegen::Engine::Emit::Write`.

/// Render one directory fence projection.
pub fn Fn(Target:&super::Target::Struct) -> String {
	let mut Names:Vec<&str> = Vec::new();

	for Name in ::Runtime::Walk::Skip::Build::Const
		.iter()
		.chain(::Runtime::Walk::Skip::Dependency::Const.iter())
		.chain(::Runtime::Walk::Skip::Generated::Const.iter())
		.chain(::Runtime::Walk::Skip::Cache::Const.iter())
	{
		Names.push(*Name);
	}

	Names.sort_unstable();

	Names.dedup();

	let mut Out = String::new();

	let _ = write!(Out, 
		"//! # {}\n//!\n//! ## Contract\n//!\n//! - `Const`: names projected from `Runtime::Walk::Skip`; do not edit.\n//!\n//! ## Limits\n//!\n//! - Thin projection of the shared fence; no per-owner names.\n\n",

		Target.Header
	);

	let _ = write!(Out, "{} Const:&[&str] = &[\n", Target.Visibility);

	for Name in &Names {
		let _ = write!(Out, "\t{Name:?},\n");
	}

	Out.push_str("];\n");

	if Target.Wrapper {
		Out.push_str(
			"\n/// Whether a watched directory entry is skipped.\npub fn Fn(Name:&str) -> bool { Const.contains(&Name) }\n",
		);
	}

	Out
}

use std::fmt::Write as _;
