//! # Repository::GitHub: the one `gh` command seam
//!
//! ## What this is
//!
//! The relation between a `gh` argument list and the one verdict a verb
//! reports: success, or the exit code that refused it.
//!
//! ## Why it exists
//!
//! `Rename` and `Default` each carried an identical copy of the invocation,
//! and `Setting` carried a third that built its own arguments. One seam
//! means every GitHub call spawns the same program with the same closed
//! stdin, and a refusal reads the same way whichever verb made it.
//!
//! ## What it refuses
//!
//! - A shell: the arguments are a list.
//! - A swallowed exit code: a non-zero exit is the verb's error, not a warning.
//!
//! Schema index: `GitHub` declares the seam and its one relation.

pub mod API {

	//! # Repository::GitHub::API: run one `gh` command through the seam
	//!
	//! ## What this is
	//!
	//! One `gh` invocation, its arguments passed as a list and its exit code
	//! turned into the verb's result.
	//!
	//! ## Why it exists
	//!
	//! The command seam is shared by every GitHub verb, so the program, the
	//! working directory and the stdin policy are stated once. A verb supplies
	//! only the arguments its call needs.
	//!
	//! ## What it refuses
	//!
	//! - A shell: the arguments are a list.
	//! - A swallowed exit code: a non-zero exit is an error carrying the code.
	//!
	//! Implementation detail: `Fn` is the only function here.

	use std::path::Path;

	use crate::Runtime::Command;

	/// Run one `gh` command through the crate's command seam.
	pub fn Fn(Args:&[String]) -> Result<(), String> {
		let Borrowed:Vec<&str> =
			Args.iter().map(|Each| Each.as_str()).collect();

		let Done = Command::Run::Fn("gh", &Borrowed, Path::new("."))
			.map_err(|Cause| Cause.to_string())?;

		match Done.Code {
			0 => Ok(()),

			Code => Err(format!("exited {}", Code)),
		}
	}
}
