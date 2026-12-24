//! # Codegen::Generator::Services::Check::Evidence: compare a manifest fact reference with its fact row
//!
//! ## Contract
//!
//! - `Fn(ID, Module, Line, SourceSha256, Actual_Module, Actual_Line,
//!   Actual_SourceSha256) -> Result<(), String>`: compare a manifest fact
//!   reference's evidence with the fact row.
//!
//! ## Limits
//!
//! - Returns the first mismatch only.

/// Compare a manifest fact reference's evidence with the fact row.
pub fn Fn(
	ID:&str,

	Module:&str,

	Line:Option<u32>,

	SourceSha256:&str,

	Actual_Module:&str,

	Actual_Line:Option<u32>,

	Actual_SourceSha256:Option<&str>,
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

	match Actual_SourceSha256 {
		Some(Value) if Value == SourceSha256 => Ok(()),

		Some(Value) => {
			Err(format!(
				"{ID}: SourceSha256 `{SourceSha256}` differs from fact `{Value}`"
			))
		},

		None => Err(format!("{ID}: fact row has no SourceSha256")),
	}
}
