//! # Validate::Check::MainThreadPolicy: infer MainThread policy overlays and reject stale authored exceptions
//!
//! ## Contract
//!
//! - `Run`: reads the Rest protocol facts and the authored Cocoon policy, calls
//!   `Codegen::Generator::MainThreadProtocolInference::Infer`, reports every
//!   inference error (stale wire override, stale legacy row, legacy row now
//!   upstream, payload index out of range without a drift flag) as an `Error`,
//!   every non-fatal finding as a `Warning`, and one `Pass` row with the
//!   inferred/authored counts.
//! - `MUST NOT` write policy or generated output (mechanism: read-only calls).
//!
//! ## Limits
//!
//! - The generator still owns emitting the typed projection; this validator
//!   gates the policy and the inference helper on every `Maintain Validate`
//!   run.

/// Run the MainThread policy inference/validation check.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Output = Report::Report::New("main-thread-policy");

	let FactsText = match std::fs::read_to_string(Root.join(
		crate::Codegen::Generator::MainThreadProtocolInference::FactsPath,
	)) {
		Ok(Text) => Text,

		Err(Why) => {
			Output.Error(
				"read facts",
				&format!("vscode-protocol.json not read: {Why}"),
			);

			return Output;
		},
	};

	let PolicyText = match std::fs::read_to_string(Root.join(
		crate::Codegen::Generator::MainThreadProtocolInference::PolicyPath,
	)) {
		Ok(Text) => Text,

		Err(Why) => {
			Output.Error(
				"read policy",
				&format!("MainThreadProtocolPolicy.json not read: {Why}"),
			);

			return Output;
		},
	};

	let Facts:Value = match serde_json::from_str(&FactsText) {
		Ok(Value_) => Value_,

		Err(Why) => {
			Output.Error(
				"parse facts",
				&format!("vscode-protocol.json invalid JSON: {Why}"),
			);

			return Output;
		},
	};

	let Policy:Value = match serde_json::from_str(&PolicyText) {
		Ok(Value_) => Value_,

		Err(Why) => {
			Output.Error(
				"parse policy",
				&format!("MainThreadProtocolPolicy.json invalid JSON: {Why}"),
			);

			return Output;
		},
	};

	match crate::Codegen::Generator::MainThreadProtocolInference::Infer::Fn(
		&Root, &Facts, &Policy,
	) {
		Err(Error) => Output.Error("policy inference", &Error),

		Ok(Result) => {
			for Finding in &Result.Findings {
				Output.Warn("policy", Finding);
			}

			Output.Pass(
				"policy inference",
				&format!(
					"wire inferred={} authored={} payload inferred={} authored={} legacy aliases={} ambiguity={} scm={}",
					Result.InferredWireCount,
					Result.AuthoredWireCount,
					Result.InferredPayloadCount,
					Result.AuthoredPayloadCount,
					Result.LegacyAliasCount,
					Result.AmbiguousNames.len(),
					Result.SCMSurfaces.len()
				),
			);
		},
	}

	Output
}

use serde_json::Value;

use crate::Validate::{Options, Report};
