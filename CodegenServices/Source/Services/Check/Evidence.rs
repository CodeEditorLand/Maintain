//! # CodegenServices::Services::Check::Evidence: compare a manifest fact reference with its fact row
//!
//! ## Contract
//!
//! - `Fn(ID, Module, Line, SourceSHA256, Actual_Module, Actual_Line,
//!   Actual_SourceSHA256) -> Result<(), String>`: compare a manifest fact
//!   reference's evidence with the fact row.
//!
//! ## Limits
//!
//! - Returns the first mismatch only.

/// Compare a manifest fact reference's evidence with the fact row.
pub fn Fn(
	ID: &str,

	Module: &str,

	Line: Option<u32>,

	SourceSHA256: &str,

	Actual_Module: &str,

	Actual_Line: Option<u32>,

	Actual_SourceSHA256: Option<&str>,
) -> Result<(), String> {
	if Module != Actual_Module {
		return Err(format!(
			"{ID}: module `{Module}` differs from fact `{Actual_Module}`"
		));
	}

	if Line != Actual_Line {
		return Err(format!(
			"{ID}: line {:?} differs from fact {:?}",
			Line, Actual_Line
		));
	}

	match Actual_SourceSHA256 {
		Some(Value) if Value == SourceSHA256 => Ok(()),

		Some(Value) => {
			Err(format!(
				"{ID}: SourceSHA256 `{SourceSHA256}` differs from fact `{Value}`"
			))
		},

		None => Err(format!("{ID}: fact row has no SourceSHA256")),
	}
}
