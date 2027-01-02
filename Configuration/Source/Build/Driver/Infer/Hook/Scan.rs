//! # Build::Driver::Infer::Hook::Scan: the `scan` hook: the pinned upstream root must exist; digest the scan input over the profile and the upstream address

/// The `scan` hook: the pinned upstream root must exist; digest the scan
/// input over the profile and the upstream address.
pub(crate) fn Fn(Context: &Context) -> Result<Outcome, String> {
	let Upstream = Context.Root.join("Dependency/Microsoft/Dependency/Editor");

	M!(Guard(
		Upstream.is_dir(),
		format!("upstream absent: {}", Upstream.display())
	));

	Ok(Outcome {
		Command: String::from("Rest facts scan"),

		Digest: Projective::File::Digest_Of::Fn(&format!(
			"scan|{}|Dependency/Microsoft/Dependency/Editor",
			Context.Profile
		)),

		Gate: String::from("upstream present"),

		Receipt: String::new(),
	})
}

use crate::Build::Driver::{
	Infer::Contract::Context::ContractContextRowType as Context,
	Procedure::Outcome::ProcedureOutcomeRow as Outcome,
};
use self::Fn as Scan;
