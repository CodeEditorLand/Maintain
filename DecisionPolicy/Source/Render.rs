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
//!   rs` with `OPERATION_CLASSES`, `Operation_Timeout_Milliseconds`,
//!   `Operation_Retry_Milliseconds`, `CHANNEL_ROUTE_SWALLOWS`,
//!   `CHANNEL_ROUTE_TIERS` and `CHANNEL_ROUTE_ALIASES`.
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

fn Rows<'A>(Output: &'A Output, Kind: &str) -> Vec<&'A Decision> {
	Output.Decisions.values().filter(|Each| Each.Kind == Kind).collect()
}

fn Parse_Operation_Class(Value: &str) -> (u64, u64) {
	let mut Timeout: u64 = 0;

	let mut Retry: u64 = 0;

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

fn Header(Output: &Output) -> String {
	Hosted::Provenance::Emit::Generator::New(
		"Maintain DecisionPolicy",
		super::Model::Version,
		super::Model::Domain,
		super::Gate::Regen,
	)
	.Code_Preamble(Some(Output.Digest.as_str()), &[])
}

/// Header of the generated Rust projection: module docs then the provenance preamble.
fn Rust_Header(Output: &Output) -> String {
	let mut Out = String::from(
		"//! # Mountain::Generated::DecisionPolicy: typed operation-class decision policy\n\
//!\n\
//! ## Contract\n\
//!\n\
//! - `SCHEMA` and `DIGEST`: schema tag and digest of the emitted decisions.\n\
//! - `OPERATION_CLASSES`: `(Class, TimeoutMilliseconds, RetryMilliseconds, Reason)`\n\
//!   rows for every operation class; `Operation_Timeout_Milliseconds` and\n\
//!   `Operation_Retry_Milliseconds` look up one class budget.\n\
//! - `CHANNEL_ROUTE_SWALLOWS`, `CHANNEL_ROUTE_TIERS` and `CHANNEL_ROUTE_ALIASES`:\n\
//!   generated channel route policy rows.\n\
//!\n\
//! ## Limits\n\
//!\n\
//! - Data and thin lookups only; consumers own the decision policy semantics over\n\
//!   the rows.\n\
//! - Generated; edit the authored policy and regenerate with\n\
//!   `cargo run -q -p Maintain -- DecisionPolicy`, never this file.\n",
	);

	Out.push_str(&Header(Output));

	Out
}

/// Render the canonical TypeScript Container row surface for one decision
/// family.
fn Row_Kind(Out: &mut String, Name: &str) {
	let _ = write!(
		Out,
		"export interface {Name}Kind extends Kind {{\n\treadonly Body: {Name}Body;\n\treadonly Name: \"{Name}\";\n\treadonly Facets: NoFacets;\n}}\n\n"
	);

	let _ = write!(Out, "export type {Name} = Container<{Name}Kind>;\n\n");

	let _ = write!(
		Out,
		"export const Create{Name} = (NoticeID: NoticeID, Body: {Name}Body, Slots: ContainerSlots<{Name}Kind> = {{}}): {Name} => CreateContainer<{Name}Kind>(NoticeID, Body, Slots);\n\n"
	);
}

/// JSDoc module header emitted before the rendered TypeScript body.
const TypeScript_Header: &str = r#"/**
 * # Common/TypeScript/Generated/DecisionPolicy/DecisionPolicy.ts: generated operation-class timeout and retry decision policy.
 *
 * @module Common/TypeScript/Generated/DecisionPolicy/DecisionPolicy
 *
 * ## Contract
 *
 * - `OperationClassDecision` types one row; `OperationClasses` maps each operation-class name to its timeout and retry budget in milliseconds and the reason the budget holds.
 * - `LookupOperationClass` returns `undefined` for an unknown class; `ResolveOperationClass` throws `Unknown operation class: <Class>` for an unknown class and returns the row otherwise.
 * - Generated from the authored operation-class policy rows by `Maintain DecisionPolicy`; never edit by hand.
 *
 * ## Limits
 *
 * - Data and thin lookup helpers only; consumers own the decision-policy semantics over the rows.
 * - Feature, capability and profile-capability defaults are not emitted here; they live in their own generated projections.
 */

"#;

/// Render the TypeScript projection consumed by Sky/Wind.
pub fn TypeScript(Output: &Output) -> String {
	let mut Banner = Header(Output);

	while Banner.ends_with('\n') {
		Banner.pop();
	}

	let mut Out = Banner;

	Out.push('\n');

	Out.push_str(TypeScript_Header);

	Out.push_str(Common::Generated::TS_Container_Import);

	Out.push_str("export interface OperationClassDecisionBody {\n\treadonly Class: string;\n\treadonly TimeoutMilliseconds: number;\n\treadonly RetryMilliseconds: number;\n\treadonly Reason: string;\n}\n\n");

	Row_Kind(&mut Out, "OperationClassDecision");

	Out.push_str("export const OperationClassDecisions: readonly OperationClassDecision[] = [\n");

	for Row in Rows(Output, "OperationClass") {
		let (Timeout, Retry) = Parse_Operation_Class(&Row.Value);

		let _ = write!(
			Out,
			"\tCreateOperationClassDecision({}, {{ Class: {}, TimeoutMilliseconds: {}, RetryMilliseconds: {}, Reason: {} }}),\n",
			format!(
				"\"OperationClassDecision:{}\"",
				Hosted::Escape::Rust::Fn(&Row.Key)
			),
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Row.Key)),
			Timeout,
			Retry,
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Row.Reason))
		);
	}

	Out.push_str("];\n\nexport const OperationClasses: Readonly<Record<string, OperationClassDecision>> = Object.fromEntries(\n\tOperationClassDecisions.map((Row): [string, OperationClassDecision] => [Row.Body.Class, Row]),\n);\n\n");

	Out.push_str("export const LookupOperationClass = (Class: string): OperationClassDecision | undefined => OperationClasses[Class];\n");

	Out.push_str("\nexport const ResolveOperationClass = (Class: string): OperationClassDecision => {\n\tconst Row = OperationClasses[Class];\n\n\tif (Row === undefined) {\n\t\tthrow new Error(`Unknown operation class: ${Class}`);\n\t}\n\n\treturn Row;\n};\n");

	Out.push_str("export interface ChannelRouteSwallowBody {\n\treadonly Channel: string;\n\treadonly Kind: string;\n\treadonly Owner: string;\n}\n\n");

	Row_Kind(&mut Out, "ChannelRouteSwallow");

	Out.push_str(
		"export const ChannelRouteSwallows: readonly ChannelRouteSwallow[] = [\n",
	);

	for Row in Rows(Output, "ChannelRouteSwallow") {
		let Channel = Parse_Field(&Row.Value, "Channel");

		let Kind = Parse_Field(&Row.Value, "Kind");

		let _ = write!(
			Out,
			"\tCreateChannelRouteSwallow({}, {{ Channel: {}, Kind: {}, Owner: {} }}),\n",
			format!(
				"\"ChannelRouteSwallow:{}:{}\"",
				Hosted::Escape::Rust::Fn(&Channel),
				Hosted::Escape::Rust::Fn(&Kind)
			),
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Channel)),
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Kind)),
			format!(
				"\"{}\"",
				Hosted::Escape::Rust::Fn(&Parse_Field(&Row.Value, "Owner"))
			)
		);
	}

	Out.push_str("];\n\nexport interface ChannelRouteTierBody {\n\treadonly Prefix: string;\n\treadonly Capability: string;\n}\n\n");

	Row_Kind(&mut Out, "ChannelRouteTier");

	Out.push_str(
		"export const ChannelRouteTiers: readonly ChannelRouteTier[] = [\n",
	);

	for Row in Rows(Output, "ChannelRouteTier") {
		let _ = write!(
			Out,
			"\tCreateChannelRouteTier({}, {{ Prefix: {}, Capability: {} }}),\n",
			format!(
				"\"ChannelRouteTier:{}\"",
				Hosted::Escape::Rust::Fn(&Row.Key)
			),
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Row.Key)),
			format!(
				"\"{}\"",
				Hosted::Escape::Rust::Fn(&Parse_Field(
					&Row.Value,
					"Capability"
				))
			)
		);
	}

	Out.push_str("];\n\nexport interface ChannelRouteAliasBody {\n\treadonly Channel: string;\n\treadonly Prefix: string;\n}\n\n");

	Row_Kind(&mut Out, "ChannelRouteAlias");

	Out.push_str(
		"export const ChannelRouteAliases: readonly ChannelRouteAlias[] = [\n",
	);

	for Row in Rows(Output, "ChannelRouteAlias") {
		let _ = write!(
			Out,
			"\tCreateChannelRouteAlias({}, {{ Channel: {}, Prefix: {} }}),\n",
			format!(
				"\"ChannelRouteAlias:{}\"",
				Hosted::Escape::Rust::Fn(&Row.Key)
			),
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Row.Key)),
			format!(
				"\"{}\"",
				Hosted::Escape::Rust::Fn(&Parse_Field(&Row.Value, "Prefix"))
			)
		);
	}

	Out.push_str("];\n");

	Out
}

/// Render the Rust projection consumed by Mountain.
pub fn Rust(Output: &Output) -> String {
	let mut Out = String::new();

	Out.push_str(&Rust_Header(Output));

	let _ = write!(
		Out,
		"pub const SCHEMA:&str = {};\n\n",
		format!("\"{}\"", Hosted::Escape::Rust::Fn(super::Model::Schema))
	);

	let _ = write!(
		Out,
		"pub const DIGEST:&str = {};\n\n",
		format!("\"{}\"", Hosted::Escape::Rust::Fn(&Output.Digest))
	);

	Out.push_str("/// (Class, TimeoutMilliseconds, RetryMilliseconds, Reason)\npub const OPERATION_CLASSES:&[(&str, u64, u64, &str)] = &[\n");

	for Row in Rows(Output, "OperationClass") {
		let (Timeout, Retry) = Parse_Operation_Class(&Row.Value);

		let _ = write!(
			Out,
			"\t({}, {}, {}, {}),\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Row.Key)),
			Timeout,
			Retry,
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Row.Reason))
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("pub fn Operation_Timeout_Milliseconds(Class:&str) -> Option<u64> {\n\tOPERATION_CLASSES.iter().find(|Row| Row.0 == Class).map(|Row| Row.1)\n}\n\n");

	Out.push_str("pub fn Operation_Retry_Milliseconds(Class:&str) -> Option<u64> {\n\tOPERATION_CLASSES.iter().find(|Row| Row.0 == Class).map(|Row| Row.2)\n}\n\n");

	Out.push_str("/// (Channel, Kind, Owner) channel route swallow policy rows\npub const CHANNEL_ROUTE_SWALLOWS:&[(&str, &str, &str)] = &[\n");

	for Row in Rows(Output, "ChannelRouteSwallow") {
		let _ = write!(
			Out,
			"\t({}, {}, {}),\n",
			format!(
				"\"{}\"",
				Hosted::Escape::Rust::Fn(&Parse_Field(&Row.Value, "Channel"))
			),
			format!(
				"\"{}\"",
				Hosted::Escape::Rust::Fn(&Parse_Field(&Row.Value, "Kind"))
			),
			format!(
				"\"{}\"",
				Hosted::Escape::Rust::Fn(&Parse_Field(&Row.Value, "Owner"))
			)
		);
	}

	Out.push_str("];\n\n/// (Prefix, Capability) channel route tier policy rows\npub const CHANNEL_ROUTE_TIERS:&[(&str, &str)] = &[\n");

	for Row in Rows(Output, "ChannelRouteTier") {
		let _ = write!(
			Out,
			"\t({}, {}),\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Row.Key)),
			format!(
				"\"{}\"",
				Hosted::Escape::Rust::Fn(&Parse_Field(
					&Row.Value,
					"Capability"
				))
			)
		);
	}

	Out.push_str("];\n\n/// (Channel, Prefix) channel route alias policy rows\npub const CHANNEL_ROUTE_ALIASES:&[(&str, &str)] = &[\n");

	for Row in Rows(Output, "ChannelRouteAlias") {
		let _ = write!(
			Out,
			"\t({}, {}),\n",
			format!("\"{}\"", Hosted::Escape::Rust::Fn(&Row.Key)),
			format!(
				"\"{}\"",
				Hosted::Escape::Rust::Fn(&Parse_Field(&Row.Value, "Prefix"))
			)
		);
	}

	Out.push_str("];\n");

	Out
}

/// Extract one `Name=Value` field from a decision value string.
fn Parse_Field(Value: &str, Name: &str) -> String {
	for Part in Value.split(';') {
		if let Some(Rest) = Part.strip_prefix(Name) {
			if let Some(Text) = Rest.strip_prefix('=') {
				return Text.to_string();
			}
		}
	}

	String::new()
}

/// Build the two typed projection artifacts under `Input.Root`.
pub fn Artifacts(
	Input: &Input,

	Output: &Output,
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
