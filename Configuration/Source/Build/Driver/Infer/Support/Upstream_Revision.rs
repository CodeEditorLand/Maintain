//! # Build::Driver::Infer::Support::Upstream_Revision: the pinned upstream revision: `git -C <upstream> rev-parse --short=11 HEAD`, or `unknown` when git cannot answer

/// The pinned upstream revision: `git -C <upstream> rev-parse --short=11
/// HEAD`, or `unknown` when git cannot answer.
pub(crate) fn Fn(Root: &std::path::Path) -> String {
	let Upstream = Root.join("Dependency/Microsoft/Dependency/Editor");

	let Upstream_Text = Upstream.to_string_lossy().into_owned();

	let Specification = Hosted::Process::Specification::Specification::New("git")
		.With_Arguments([
			"-C",
			Upstream_Text.as_str(),
			"rev-parse",
			"--short=11",
			"HEAD",
		]);

	let Cancel = Hosted::Process::Cancellation::New();

	match Hosted::Process::Run::Block(&Specification, &Cancel) {
		Ok(Outcome) if Outcome.Success => {
			let Text = Outcome.Stdout.Text().trim().to_string();

			match Text.is_empty() {
				true => String::from("unknown"),

				false => Text,
			}
		},

		_ => String::from("unknown"),
	}
}

use crate::Build::Driver::{
	Infer::Pipeline::Run::Fn as Run,
	Procedure::Outcome::ProcedureOutcomeRow as Outcome,
};
use self::Fn as Upstream_Revision;
