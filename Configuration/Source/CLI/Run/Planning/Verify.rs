//! # CLI::Run::Planning::Verify: Compare two trees byte for byte: the replay gate.
//!
//! ## Contract
//!
//! - `Fn(<A>, <B>) -> Type<()>`: the `Verify` verb: Compare two trees byte for
//!   byte: the replay gate.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Compare two trees byte for byte: the replay gate.
pub fn Fn(A: Option<String>, B: Option<String>) -> ErrorResultType<()> {
	let A = A.ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(String::from(
			"Verify needs --A <tree>",
		))
	})?;

	let B = B.ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(String::from(
			"Verify needs --B <tree>",
		))
	})?;

	let Report =
		::Verify::Fn::Fn(std::path::Path::new(&A), std::path::Path::new(&B))
			.map_err(|Each| {
				::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge(
					format!("{Each}"),
				)
			})?;

	if Report.Identical {
		println!("identical: {} file(s) compared", Report.Compared);

		return Ok(());
	}

	println!(
		"diverged: {} of {} file(s)",
		Report.Divergences.len(),
		Report.Compared
	);

	for Each in &Report.Divergences {
		println!("  {}  A={}  B={}", Each.Path, Each.A, Each.B);
	}

	if Report.Truncated {
		println!(
			"  (truncated at {} divergences)",
			::Verify::Replay::Cap::Const
		);
	}

	// A gate that reports a divergence must fail, or it is a log line.
	Err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
		"replay diverged: {} file(s)",
		Report.Divergences.len()
	)))
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
