//! # Console::Rest_Reducer: Run a Rest reducer through the Rest binary, which links Rest's own
//!
//! ## Contract
//!
//! - `Fn`: Run a Rest reducer through the Rest binary, which links Rest's own
//!
//! ## Limits
//!
//! - One leaf of `Console`; the parent module owns the shared contract.

/// Run a Rest reducer through the Rest binary, which links Rest's own
/// handlers. Maintain does not depend on Rest, so the Console reaches a
/// Rest-owned reducer by running the verb that owns the work.
pub fn Fn(ID:&str) -> Result<String, String> {

	let Verb = match ID {
		"Rest/Scan" => "facts",

		"Rest/Model" => "model",

		Other => {
			return Err(format!("no external verb for `{Other}`"));
		},
	};

	let Root = crate::Runtime::Root::Fn::Fn()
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

	let Output = std::process::Command::new(&Binary)
		.arg(Verb)
		.output()
		.map_err(|Error| format!("Rest {Verb} failed to start: {Error}"))?;

	match Output.status.success() {
		true => {
			Ok(format!(
				"derive {ID} -> Rest {Verb} ran ({} byte(s) of output)",

				Output.stdout.len()
			))
		},

		false => {
			Err(format!(
				"Rest {Verb} exited {}: {}",

				Output.status,

				String::from_utf8_lossy(&Output.stderr).trim()
			))
		},
	}
}
