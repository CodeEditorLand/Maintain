//! # StateAuthority::Gate::Check: check the committed StateAuthority.ts projection is fresh and valid

/// Check that the committed StateAuthority.ts projection is fresh and valid.
///
/// # Errors
///
/// Returns the drift findings naming the derivation error or stale/missing
/// artifact with the exact regeneration command.
pub fn Fn(Root: &std::path::Path) -> Result<(), String> {
	let (Outcome, Measured) = Hosted::Stage::Measure(|| Check_Inner(Root));

	let Detail = match &Outcome {
		Ok(()) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
		},

		Err(_) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false)
		},
	};

	::Generator::Stage::Record(
		"Maintain.StateAuthority.Check",
		"Element/Maintain/StateAuthority/Source/Library.rs",
		Measured,
		Detail,
	);

	Outcome
}

use crate::Gate::Check_Inner::Fn as Check_Inner;
