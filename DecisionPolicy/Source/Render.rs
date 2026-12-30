//! # DecisionPolicy::Render: emit only typed TS/Rust projections (no JSON)
//!
//! ## Contract
//!
//! - `TypeScript(Output)`:
//!   `Element/Common/TypeScript/Generated/DecisionPolicy/DecisionPolicy.ts`
//!   with `OperationClasses`, `LookupOperationClass` and
//!   `ResolveOperationClass` only.
//! - `Rust(Output)`:
//!   `Element/Mountain/Configuration/Generated/DecisionPolicy/DecisionPolicy.
//!   rs` with `OPERATION_CLASSES`, `Operation_Timeout_Milliseconds` and
//!   `Operation_Retry_Milliseconds` only.
//! - `Artifacts(Input, Output)`: the two typed files above under `Input.Root`.
//!   No JSON artifact is emitted: the in-memory `Output` is a typed `BBTreeMap`
//!   and consumers read the generated typed projections. Feature, capability
//!   and profile-capability defaults are never rendered here; they belong to
//!   the existing `Maintain.FeatureCore` projections.
//!
//! ## Limits
//!
//! - Rendering is deterministic and contains no timestamps; a changed digest
//!   changes both artifacts. Generated files are written only by
//!   `Machine::Emit::<Derive::Domain>`, never by hand.

fn Quote(Text:&str) -> String {
	let mut Out = String::with_capacity(Text.len() + 2);

	Out.push('"');

	for Ch in Text.chars() {
		match Ch {
			'\\' => Out.push_str("\\\\"),

			'"' => Out.push_str("\\\""),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			Other => Out.push(Other),
		}
	}

	Out.push('"');

	Out
}

fn Rows<'A>(Output:&'A Output, Kind:&str) -> Vec<&'A Decision> {
	Output.Decisions.values().filter(|Each| Each.Kind == Kind).collect()
}

fn Parse_Operation_Class(Value:&str) -> (u64, u64) {
	let mut Timeout:u64 = 0;

	let mut Retry:u64 = 0;

	for Part in Value.split(';') {
		if let Some(Text) = Part.strip_prefix("TimeoutMs=") {
			Timeout = Text.parse().unwrap_or(0);
		}

		if let Some(Text) = Part.strip_prefix("RetryMs=") {
			Retry = Text.parse().unwrap_or(0);
		}
	}

	(Timeout, Retry)
}

fn Header(Output:&Output) -> String {
	Hosted::Provenance::Emit::Generator::New(
		"Maintain DecisionPolicy",
		super::Model::Version,
		super::Model::Domain,
		super::Gate::Regen,
	)
	.Code_Preamble(Some(Output.Digest.as_str()), &[])
}

/// Render the TypeScript projection consumed by Sky/Wind.
pub fn TypeScript(Output:&Output) -> String {
	let mut Out = String::new();

	Out.push_str(&Header(Output));

	Out.push_str("export interface OperationClassDecision {\n\treadonly TimeoutMilliseconds: number;\n\treadonly RetryMilliseconds: number;\n\treadonly Reason: string;\n}\n\n");

	Out.push_str("const OperationClassRows: readonly (readonly [string, number, number, string])[] = [\n");

	for Row in Rows(Output, "OperationClass") {
		let (Timeout, Retry) = Parse_Operation_Class(&Row.Value);

		let _ = write!(
			Out,
			"\t[{}, {}, {}, {}],\n",
			Quote(&Row.Key),
			Timeout,
			Retry,
			Quote(&Row.Reason)
		);
	}

	Out.push_str("];\n\nexport const OperationClasses: Readonly<Record<string, OperationClassDecision>> = Object.fromEntries(\n\tOperationClassRows.map(([Key, TimeoutMilliseconds, RetryMilliseconds, Reason]): [string, OperationClassDecision] => [Key, { TimeoutMilliseconds, RetryMilliseconds, Reason }]),\n);\n\n");

	Out.push_str("export const LookupOperationClass = (Class: string): OperationClassDecision | undefined => OperationClasses[Class];\n");

	Out.push_str("\nexport const ResolveOperationClass = (Class: string): OperationClassDecision => {\n\tconst Row = OperationClasses[Class];\n\n\tif (Row === undefined) {\n\t\tthrow new Error(`Unknown operation class: ${Class}`);\n\t}\n\n\treturn Row;\n};\n");

	Out
}

/// Render the Rust projection consumed by Mountain.
pub fn Rust(Output:&Output) -> String {
	let mut Out = String::new();

	Out.push_str(&Header(Output));

	let _ = write!(
		Out,
		"pub const SCHEMA:&str = {};\n\n",
		Quote(super::Model::Schema)
	);

	let _ =
		write!(Out, "pub const DIGEST:&str = {};\n\n", Quote(&Output.Digest));

	Out.push_str("/// (Class, TimeoutMilliseconds, RetryMilliseconds, Reason)\npub const OPERATION_CLASSES:&[(&str, u64, u64, &str)] = &[\n");

	for Row in Rows(Output, "OperationClass") {
		let (Timeout, Retry) = Parse_Operation_Class(&Row.Value);

		let _ = write!(
			Out,
			"\t({}, {}, {}, {}),\n",
			Quote(&Row.Key),
			Timeout,
			Retry,
			Quote(&Row.Reason)
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("pub fn Operation_Timeout_Milliseconds(Class:&str) -> Option<u64> {\n\tOPERATION_CLASSES.iter().find(|Row| Row.0 == Class).map(|Row| Row.1)\n}\n\n");

	Out.push_str("pub fn Operation_Retry_Milliseconds(Class:&str) -> Option<u64> {\n\tOPERATION_CLASSES.iter().find(|Row| Row.0 == Class).map(|Row| Row.2)\n}\n");

	Out
}

/// Build the two typed projection artifacts under `Input.Root`.
pub fn Artifacts(
	Input:&Input,

	Output:&Output,
) -> Vec<Hosted::Derivation::Artifact> {
	vec![
		Hosted::Derivation::Artifact::New(
			Input.Root.join(super::Model::TypeScript_Artifact),
			TypeScript(Output),
		),
		Hosted::Derivation::Artifact::New(
			Input.Root.join(super::Model::Rust_Artifact),
			Rust(Output),
		),
	]
}

use std::fmt::Write as _;

use super::{
	Derive::Input,
	Model::{Decision, Output},
};
