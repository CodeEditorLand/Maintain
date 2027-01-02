//! # Console::Rest_Reducer: run a Rest reducer through the Rest binary, which links Rest's own handlers
//!
//! ## Contract
//!
//! - `Fn`: run a Rest reducer through the Rest binary, which links Rest's own
//!   handlers.
//!
//! ## Limits
//!
//! - One leaf of `Console`; the parent module owns the shared contract.

/// Run a Rest reducer through the Rest binary, which links Rest's own
/// handlers. Maintain does not depend on Rest, so the Console reaches a
/// Rest-owned reducer by running the verb that owns the work.
pub fn Fn(ID: &str) -> Result<String, String> {
	let Verb = match ID {
		"Rest/Scan" => "facts",

		"Rest/Model" => "model",

		Other => {
			return Err(format!("no external verb for `{Other}`"));
		},
	};

	let Root = ::Runtime::Root::Fn::Fn()
		.map_err(|Error| format!("Land root unresolved: {Error:?}"))?;

	let Candidates = [
		format!("Target/debug/Rest{}", std::env::consts::EXE_SUFFIX),
		format!("Target/release/Rest{}", std::env::consts::EXE_SUFFIX),
	];

	let Binary = Candidates
		.iter()
		.map(|Relative| Root.join(Relative.as_str()))
		.find(|Path| Path.is_file())
		.ok_or_else(|| {
			String::from("no Rest binary under Target/debug or Target/release")
		})?;

	let Specification = Hosted::Process::Specification::Specification::New(Binary.clone())
		.With_Arguments([Verb]);

	let Cancel = Hosted::Process::Cancellation::New();

	let Outcome = Hosted::Process::Run::Block(&Specification, &Cancel)
		.map_err(|Error| format!("Rest {Verb} failed to start: {Error}"))?;

	match Outcome.Success {
		true => {
			Ok(format!(
				"derive {ID} -> Rest {Verb} ran ({} byte(s) of output)",
				Outcome.Stdout.Len()
			))
		},

		false => {
			Err(format!(
				"Rest {Verb} exited {}: {}",
				match Outcome.ExitCode {
					Some(Code) => Code.to_string(),

					None => String::from("signal"),
				},
				Outcome.Stderr.Text().trim()
			))
		},
	}
}
