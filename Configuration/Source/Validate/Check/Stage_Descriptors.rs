//! # Validate::Check::Stage_Descriptors: the semantic build stage descriptor table is internally consistent
//!
//! ## Contract
//!
//! - `Run(Options)`: calls `Build::Pipeline::Validate_Descriptors()` and
//!   reports one pass row when every semantic stage has exactly one descriptor
//!   row in declaration order with a unique non-empty
//!   ID/Label/Owner/Command/Green/Red, unique non-empty
//!   Inputs/Outputs/Owner_Inputs selectors, declared acyclic dependencies and a
//!   valid `Container<BuildStageKind>` projection; reports one error naming the
//!   first violated invariant otherwise.
//! - Read-only: it reads only the compile-time descriptor table; no filesystem
//!   access, no writes, no builds.
//!
//! ## Limits
//!
//! - Pure table consistency only; whether each stage body reaches its declared
//!   owner stays with `Build::Driver::Integrality` and the gate rows.

/// Runs the semantic stage descriptor consistency validation.
pub fn Run(_Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let mut Out = Report::Report::New("stage-descriptors");

	match crate::Build::Pipeline::Validate_Descriptors() {
		Ok(()) => Out.Pass(
			"stage-descriptors-consistent",

			"every semantic stage has one descriptor row in declaration order with unique ids, owners, selectors, acyclic declared dependencies and a valid Container<BuildStageKind> projection",
		),

		Err(Cause) => Out.Error("stage-descriptors-consistent", &Cause),
	}

	Out
}

use ::ValidateModel::{Options, Report};
