//! # Format::Model::Run::External: Hand each file to the program that owns its language.
//!
//! ## Contract
//!
//! - `Fn`: run every external program declared by `Kind::Pass::Rows`, in report
//!   order (`Show_Order`), handing each program the paths of its pass in walk
//!   order.
//! - `MUST` name the programs only through the `External` column of the pass
//!   rows (mechanism: the row loop).
//!
//! ## Limits
//!
//! - The programs write their targets directly; this leaf takes no backup. The
//!   caller (`Model::Run::Fn`) snapshots parser-scanned non-test targets
//!   through `Integrity::Backup::Take` before this pass, and restores them when
//!   the pass fails or `Scan::Targets` refuses the rewritten output.
//! - One leaf of `Format::Model::Run`; the parent module owns the shared
//!   contract.

/// Hand each file to the program that owns its language.
///
/// # Errors
///
/// Returns `Err` when a program cannot be started or the pool fails.
pub fn Fn(LandRoot: &Path, Targets: &[Target::Struct]) -> ErrorResultType<()> {
	let mut Ordered: Vec<&crate::Kind::Pass::Row> = crate::Kind::Pass::Rows
		.iter()
		.filter(|Each| Each.External.is_some())
		.collect();

	Ordered.sort_by_key(|Each| Each.Show_Order);

	for Each in Ordered {
		let Program = match Each.External {
			Some(Program) => Program,

			None => continue,
		};

		let Paths = crate::Model::Run::Collect::Fn(Targets, Each.Kind);

		Program(LandRoot, &Paths)?;
	}

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::Target;
