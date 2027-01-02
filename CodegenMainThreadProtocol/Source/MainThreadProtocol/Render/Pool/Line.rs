//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Line: render the shared pool and decoder lines
//!
//! ## Contract
//!
//! - `Fn(Pool:&Pool) -> String`: render the pooled string, payload and guard
//!   arrays and the pooled-string, payload, guard, provider-owner and
//!   refresh-route decoder helpers.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool`;
//!   the parent module owns the shared contract.

/// Render the shared pool and decoder lines.
pub fn Fn(Pool: &Pool) -> String {
	let Strings = Pool
		.Strings
		.iter()
		.map(|Text| format!("\t{},", JSON_Row(&Value::String(Text.clone()))))
		.collect::<Vec<String>>()
		.join("\n");

	let Payloads = Pool
		.Payloads
		.iter()
		.map(|Payload| format!("\t{},", JSON_Row(Payload)))
		.collect::<Vec<String>>()
		.join("\n");

	let Guards = Pool
		.Guards
		.iter()
		.map(|Guard| format!("\t{},", JSON_Row(Guard)))
		.collect::<Vec<String>>()
		.join("\n");

	[
		"type MainThreadPooledString = string | number;",

		"",

		"const MainThreadProtocolStringPool: readonly string[] = [",

		Strings.as_str(),

		"];",

		"",

		"const DecodeMainThreadProtocolString = (Value: MainThreadPooledString): string =>",

		"\ttypeof Value === \"number\" ? MainThreadProtocolStringPool[Value]! : Value;",

		"",

		"const MainThreadProtocolPayloadPool: readonly MainThreadPayloadMapping[] = [",

		Payloads.as_str(),

		"];",

		"",

		"const DecodeMainThreadPayload = (Value: number): MainThreadPayloadMapping => {",

		"\tconst Payload = MainThreadProtocolPayloadPool[Value]!;",

		"",

		"\tif (Payload.Kind === \"Object\") {",

		"\t\treturn { ...Payload, Fields: { ...Payload.Fields } };",

		"\t}",

		"",

		"\treturn { ...Payload } as MainThreadPayloadMapping;",

		"};",

		"",

		"const MainThreadProtocolGuardPool: readonly MainThreadGuard[] = [",

		Guards.as_str(),

		"];",

		"",

		"const DecodeMainThreadGuard = (Value: number | null): MainThreadGuard | null =>",

		"\tValue === null ? null : { Condition: MainThreadProtocolGuardPool[Value]!.Condition, YieldTo: MainThreadProtocolGuardPool[Value]!.YieldTo };",

		"",

		"const DecodeMainThreadProviderIDOwner = (",

		"\tValue: readonly [Key: MainThreadPooledString, MintedBy: MainThreadPooledString, Namespace: MainThreadPooledString] | null,",

		"): MainThreadProviderIDOwner | null =>",

		"\tValue === null",

		"\t\t? null",

		"\t\t: {",

		"\t\t\tKey: DecodeMainThreadProtocolString(Value[0]),",

		"\t\t\tMintedBy: DecodeMainThreadProtocolString(Value[1]) as MainThreadProviderIDOwner[\"MintedBy\"],",

		"\t\t\tNamespace: DecodeMainThreadProtocolString(Value[2]),",

		"\t\t};",

		"",

		"const DecodeMainThreadRefreshRoute = (",

		"\tValue: readonly [Feature: MainThreadPooledString, SkyChannel: MainThreadPooledString, MountainEffect: MainThreadPooledString] | null,",

		"): MainThreadRefreshRoute | null =>",

		"\tValue === null",

		"\t\t? null",

		"\t\t: {",

		"\t\t\tFeature: DecodeMainThreadProtocolString(Value[0]),",

		"\t\t\tMountainEffect: DecodeMainThreadProtocolString(Value[2]),",

		"\t\t\tSkyChannel: DecodeMainThreadProtocolString(Value[1]),",

		"\t\t};",
	]
	.join("\n")
}

use serde_json::Value;

use crate::MainThreadProtocol::Render::Pool::{
	Field::JSONRow::Fn as JSON_Row,
	State::Struct as Pool,
};
