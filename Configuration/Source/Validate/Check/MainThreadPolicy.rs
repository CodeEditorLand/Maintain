//! # Validate::Check::MainThreadPolicy: infer MainThread policy overlays and reject stale authored exceptions
//!
//! ## Contract
//!
//! - `Run`: reads the Rest protocol facts and the authored Cocoon policy, calls
//!   `Codegen::Generator::MainThreadProtocolInference::Infer`, reports every
//!   inference error (stale wire override, stale legacy row, legacy row now
//!   upstream, payload index out of range without a drift flag, stale or
//!   implicit ownership exception, implicit Split, or raw relay plus Mountain
//!   forwarding without an explicit non-overlapping side-effect contract) as an
//!   `Error`, every non-fatal finding as a `Warning`, and one `Pass` row with
//!   the inferred/authored counts.
//! - `Run` also runs the generated-contract structural conformance dry run
//!   (`Codegen::Generator::MainThreadProtocol::Fn(Root, true)`): every upstream
//!   `MainThread*Shape` method must derive one row with an explicit ownership
//!   contract, no row may be an implicit Split, and raw relay plus Mountain
//!   forwarding is refused unless the row is an explicit Split with `SideEffect
//!   = NonOverlapping`. A dry run writes neither the generated TypeScript
//!   projection nor the derived redb rows.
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

	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Facts = match Store::Upstream::VSCodeProtocol::Read(&Store) {
		Ok(Facts) => Facts,

		Err(Why) => {
			Output.Error(
				"read facts",

				&format!("vscode protocol rows not read: {Why}"),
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

	match crate::Codegen::Generator::MainThreadProtocolInference::Infer(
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
					"wire inferred={} authored={} payload inferred={} authored={} legacy aliases={} ambiguity={} scm={} ownership authored={}",

					Result.InferredWireCount,

					Result.AuthoredWireCount,

					Result.InferredPayloadCount,

					Result.AuthoredPayloadCount,

					Result.LegacyAliasCount,

					Result.AmbiguousNames.len(),

					Result.SCMSurfaces.len(),

					Result.AuthoredOwnershipCount
				),
			);

			match crate::Codegen::Generator::MainThreadProtocol::Fn(
				&Root, true,
			) {
				Ok(_) => Output.Pass(
					"contract rows",

					"every upstream MainThread method has an explicit ownership contract; raw relay and Mountain forwarding are mutually exclusive unless the row is an explicit Split with NonOverlapping side effects",
				),

				Err(Why) => Output.Error(
					"contract rows",

					&format!(
						"generated MainThread ownership contract is not conformant: {Why}"
					),
				),
			}
		},
	}

	Output
}

use serde_json::Value;

use crate::Validate::{Options, Report};
