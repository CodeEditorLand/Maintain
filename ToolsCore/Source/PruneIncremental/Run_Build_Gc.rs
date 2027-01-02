//! # ToolsCore::PruneIncremental::Run_Build_Gc: one public prune leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Run_Build_Gc` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Best-effort pre/post incremental GC hook for `Maintain Build`, enabled only
/// by `LAND_BUILD_GC`. Failures and active-build refusals are printed and
/// never fail the build.
pub fn Fn(Root: &Path, Phase: &str) {
	let Mode = Build_Gc_Mode();

	if Mode == Build_Gc_Mode::Off {
		return;
	}

	let Apply = Mode == Build_Gc_Mode::Apply;

	let Keep = Hosted::Environment::Read::String("LAND_BUILD_GC_KEEP")
		.and_then(|Each| Each.trim().parse::<usize>().ok())
		.filter(|Each| *Each >= 1)
		.unwrap_or(1);

	println!(
		"\n[build-gc:{Phase}] Maintain Clean Incremental {} (LAND_BUILD_GC)",
		if Apply { "PRUNE" } else { "DRY-RUN" }
	);

	let Options = Options {
		Scope: Scope::Incremental,

		Apply,

		Force: false,

		Keep,

		TargetDir: None,

		Profile: None,

		Budget: None,

		JSON: false,
	};

	let Code = Execute(Root, &Options);

	if Code != 0 {
		eprintln!(
			"[build-gc:{Phase}] Maintain Clean exited {Code}; continuing without deleting."
		);
	}
}


use super::Execute::Fn as Execute;
use super::Build_Gc_Mode::Fn as Build_Gc_Mode;
use super::Options::Struct as Options;
use super::Scope::Enum as Scope;
use super::Gc_Mode::Enum as Build_Gc_Mode;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
