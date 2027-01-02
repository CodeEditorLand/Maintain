//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::TypeScript: render the generated MainThread protocol TypeScript module
//!
//! ## Contract
//!
//! - `Fn(Derived:&Derived) -> String`: format the derived rows into the emitted
//!   TypeScript module: provenance, method table, shape rows, positional row
//!   arrays, shared string/payload/guard pools, decoders, parameter-shape and
//!   payload derivations, and the protocol digest.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Render`; the
//!   parent module owns the shared contract.

/// Render the generated MainThread protocol TypeScript module.
pub fn Fn(Derived: &Derived) -> String {
	let ProvenanceLine = format!(
		"export const MainThreadProtocolProvenance: MainThreadProtocolProvenanceRecord = {};",
		JSON(&Derived.Provenance)
	);

	let Pool = Build_Pool(Derived);

	// Row bodies are independent per method row; render them concurrently on
	// the shared Maintain pool and join in table order so the module bytes are
	// identical to a sequential pass.
	let Row_Entries: Vec<(&String, &Value)> = Derived.Rows.iter().collect();

	let RowsBody = ::Runtime::Pool::Ordered::Fn::Fn(&Row_Entries, |Entry| {
		let (_, Row) = *Entry;

		Ok::<String, ::Generator::Runtime::Error::RuntimeErrorEnum>(format!(
			"\t{},",
			Method_Row_Positional(&Pool, Row)
		))
	})
	.unwrap_or_else(|_| {
		Row_Entries
			.iter()
			.map(|Entry| {
				let (_, Row) = *Entry;

				format!("\t{},", Method_Row_Positional(&Pool, Row))
			})
			.collect()
	})
	.join("\n");

	let RowsLine = [
		"type MainThreadMethodRowValues = readonly [",

		"\tShape: MainThreadPooledString,",

		"\tMethod: MainThreadPooledString,",

		"\tWire: MainThreadPooledString,",

		"\tOwner: MainThreadPooledString,",

		"\tReason: MainThreadPooledString,",

		"\tParameters: readonly (readonly [Name: MainThreadPooledString, Type: MainThreadPooledString, Optional: boolean, Rest: boolean])[],",

		"\tTypeNames: readonly MainThreadPooledString[],",

		"\tReturnType: MainThreadPooledString,",

		"\tReturnVoid: boolean,",

		"\tEvent: boolean,",

		"\tRegister: boolean,",

		"\tPayload: number,",

		"\tRawRelay: boolean,",

		"\tMountainForward: boolean,",

		"\tStockReply: MainThreadPooledString,",

		"\tMountainReply: MainThreadPooledString,",

		"\tRequiresReplyRouting: boolean,",

		"\tEventForwarding: MainThreadPooledString,",

		"\tRefresh: readonly [Feature: MainThreadPooledString, SkyChannel: MainThreadPooledString, MountainEffect: MainThreadPooledString] | null,",

		"\tSideEffect: MainThreadPooledString,",

		"\tProviderIDOwner: readonly [Key: MainThreadPooledString, MintedBy: MainThreadPooledString, Namespace: MainThreadPooledString] | null,",

		"\tObjectKey: MainThreadPooledString,",

		"\tGuard: number | null,",

		"\tOrigin: MainThreadPooledString,",

		"];",

		"",

		"const MainThreadMethodRowValues: readonly MainThreadMethodRowValues[] = [",

		RowsBody.as_str(),

		"];",

		"",

		"const DecodeMainThreadMethodRow = (Values: MainThreadMethodRowValues): [string, MainThreadMethodRow] => {",

		"\tconst [ShapeRef, MethodRef, WireRef, OwnerRef, ReasonRef, Parameters, TypeNames, ReturnTypeRef, ReturnVoid, Event, Register, PayloadIndex, RawRelay, MountainForward, StockReplyRef, MountainReplyRef, RequiresReplyRouting, EventForwardingRef, Refresh, SideEffectRef, ProviderIDOwner, ObjectKeyRef, Guard, OriginRef] = Values;",

		"",

		"\tconst Shape = DecodeMainThreadProtocolString(ShapeRef);",

		"",

		"\tconst Method = DecodeMainThreadProtocolString(MethodRef);",

		"",

		"\tconst Wire = DecodeMainThreadProtocolString(WireRef);",

		"",

		"\tconst Owner = DecodeMainThreadProtocolString(OwnerRef) as MainThreadOwner;",

		"",

		"\tconst Reason = DecodeMainThreadProtocolString(ReasonRef);",

		"",

		"\tconst ReturnType = DecodeMainThreadProtocolString(ReturnTypeRef);",

		"",

		"\tconst StockReply = DecodeMainThreadProtocolString(StockReplyRef) as MainThreadStockReply;",

		"",

		"\tconst MountainReply = DecodeMainThreadProtocolString(MountainReplyRef) as MainThreadMountainReply;",

		"",

		"\tconst EventForwarding = DecodeMainThreadProtocolString(EventForwardingRef) as MainThreadEventForwarding;",

		"",

		"\tconst SideEffect = DecodeMainThreadProtocolString(SideEffectRef) as MainThreadSideEffect;",

		"",

		"\tconst ObjectKey = DecodeMainThreadProtocolString(ObjectKeyRef);",

		"",

		"\tconst Origin = DecodeMainThreadProtocolString(OriginRef) as MainThreadOrigin;",

		"",

		"\treturn [",

		"\t\t`${Shape}/${Method}`,",

		"\t\t{",

		"\t\t\tShape,",

		"\t\t\tMethod,",

		"\t\t\tWire,",

		"\t\t\tOwner,",

		"\t\t\tReason,",

		"\t\t\tParameters: Parameters.map(([Name, Type, Optional, Rest]) => ({ Name: DecodeMainThreadProtocolString(Name), Type: DecodeMainThreadProtocolString(Type), Optional, Rest })),",

		"\t\t\tTypeNames: TypeNames.map((Each) => DecodeMainThreadProtocolString(Each)),",

		"\t\t\tReturnType,",

		"\t\t\tReturnVoid,",

		"\t\t\tEvent,",

		"\t\t\tRegister,",

		"\t\t\tPayload: DecodeMainThreadPayload(PayloadIndex),",

		"\t\t\tRawRelay,",

		"\t\t\tMountainForward,",

		"\t\t\tStockReply,",

		"\t\t\tMountainReply,",

		"\t\t\tRequiresReplyRouting,",

		"\t\t\tEventForwarding,",

		"\t\t\tRefresh: DecodeMainThreadRefreshRoute(Refresh),",

		"\t\t\tSideEffect,",

		"\t\t\tProviderIDOwner: DecodeMainThreadProviderIDOwner(ProviderIDOwner),",

		"\t\t\tObjectKey,",

		"\t\t\tGuard: DecodeMainThreadGuard(Guard),",

		"\t\t\tOrigin,",

		"\t\t},",

		"\t];",

		"};",

		"",

		"export const MainThreadMethodRows: Readonly<Record<string, MainThreadMethodRow>> = Object.fromEntries(MainThreadMethodRowValues.map(DecodeMainThreadMethodRow));",
	]
	.join("\n");

	let Contract_Entries: Vec<(&String, &Value)> =
		Derived.Raw_Method_Table.iter().collect();

	let ContractsBody =
		::Runtime::Pool::Ordered::Fn::Fn(&Contract_Entries, |Entry| {
			let (Key, Value) = *Entry;

			Ok::<String, ::Generator::Runtime::Error::RuntimeErrorEnum>(
				format!("\t{},", Raw_Contract_Positional(&Pool, Key, Value)),
			)
		})
		.unwrap_or_else(|_| {
			Contract_Entries
				.iter()
				.map(|Entry| {
					let (Key, Value) = *Entry;

					format!("\t{},", Raw_Contract_Positional(&Pool, Key, Value))
				})
				.collect()
		})
		.join("\n");

	let RawContractsLine = [
		"type MainThreadRawMethodContractValues = readonly [",

		"\tKey: MainThreadPooledString,",

		"\tOwner: MainThreadPooledString,",

		"\tShapes: readonly MainThreadPooledString[],",

		"\tAmbiguous: boolean,",

		"\tRawRelay: boolean,",

		"\tMountainForward: boolean,",

		"\tStockReply: MainThreadPooledString,",

		"\tMountainReply: MainThreadPooledString,",

		"\tRequiresReplyRouting: boolean,",

		"\tEventForwarding: MainThreadPooledString,",

		"\tSideEffect: MainThreadPooledString,",

		"\tGuard: number | null,",

		"\tOrigin: MainThreadPooledString,",

		"\tReason: MainThreadPooledString,",

		"];",

		"",

		"const MainThreadRawMethodContractValues: readonly MainThreadRawMethodContractValues[] = [",

		ContractsBody.as_str(),

		"];",

		"",

		"const DecodeMainThreadRawMethodContract = (Values: MainThreadRawMethodContractValues): [string, MainThreadRawMethodContract] => {",

		"\tconst [KeyRef, OwnerRef, Shapes, Ambiguous, RawRelay, MountainForward, StockReplyRef, MountainReplyRef, RequiresReplyRouting, EventForwardingRef, SideEffectRef, Guard, OriginRef, ReasonRef] = Values;",

		"",

		"\treturn [",

		"\t\tDecodeMainThreadProtocolString(KeyRef),",

		"\t\t{",

		"\t\t\tOwner: DecodeMainThreadProtocolString(OwnerRef) as MainThreadOwner,",

		"\t\t\tShapes: Shapes.map((Each) => DecodeMainThreadProtocolString(Each)),",

		"\t\t\tAmbiguous,",

		"\t\t\tRawRelay,",

		"\t\t\tMountainForward,",

		"\t\t\tStockReply: DecodeMainThreadProtocolString(StockReplyRef) as MainThreadStockReply,",

		"\t\t\tMountainReply: DecodeMainThreadProtocolString(MountainReplyRef) as MainThreadMountainReply,",

		"\t\t\tRequiresReplyRouting,",

		"\t\t\tEventForwarding: DecodeMainThreadProtocolString(EventForwardingRef) as MainThreadEventForwarding,",

		"\t\t\tSideEffect: DecodeMainThreadProtocolString(SideEffectRef) as MainThreadSideEffect,",

		"\t\t\tGuard: DecodeMainThreadGuard(Guard),",

		"\t\t\tOrigin: DecodeMainThreadProtocolString(OriginRef) as MainThreadOrigin,",

		"\t\t\tReason: DecodeMainThreadProtocolString(ReasonRef),",

		"\t\t},",

		"\t];",

		"};",

		"",

		"export const MainThreadRawMethodContracts: Readonly<Record<string, MainThreadRawMethodContract>> = Object.fromEntries(MainThreadRawMethodContractValues.map(DecodeMainThreadRawMethodContract));",
	]
	.join("\n");

	let MethodTableLine = format!(
		"export const MainThreadMethodTable: Readonly<Record<string, string>> = {};",
		JSON(&Value::Object(
			Derived
				.Method_Table
				.iter()
				.map(|(Key, Wire)| (Key.clone(), json!(Wire)))
				.collect()
		))
	);

	let LegacyPayloadAliasesLine = format!(
		"const MainThreadLegacyPayloadAliases: Readonly<Record<string, string>> = {};",
		JSON(&Value::Object(
			Derived
				.Legacy_Payload_Aliases
				.iter()
				.map(|(Method, AliasOf)| {
					(Method.clone(), Value::String(AliasOf.clone()))
				})
				.collect()
		))
	);

	let ParameterShapesLine = [
		"export const MainThreadParameterShapes: Readonly<Record<string, readonly MainThreadParameterShape[]>> =",

		"\tObject.fromEntries(",

		"\t\tObject.entries(MainThreadMethodRows).map(",

		"\t\t\t([Key, Row]): [string, readonly MainThreadParameterShape[]] => [Key, Row.Parameters],",

		"\t\t),",

		"\t);",
	]
	.join("\n");

	let PayloadLine = [
		"const MainThreadPayloadMethods = new Set<string>();",

		"",

		"const MainThreadPayloadEntries: Array<[string, MainThreadPayloadMapping]> = [];",

		"",

		"for (const Row of Object.values(MainThreadMethodRows)) {",

		"\tif (MainThreadPayloadMethods.has(Row.Method)) continue;",

		"",

		"\tMainThreadPayloadMethods.add(Row.Method);",

		"",

		"\tMainThreadPayloadEntries.push([Row.Method, Row.Payload]);",

		"}",

		"",

		"for (const [Method, AliasOf] of Object.entries(MainThreadLegacyPayloadAliases)) {",

		"\tconst Row = MainThreadMethodRows[AliasOf];",

		"",

		"\tif (!Row) {",

		"\t\tthrow new Error(`MainThread legacy payload alias ${AliasOf} has no method row`);",

		"\t}",

		"",

		"\tMainThreadPayloadEntries.push([Method, Row.Payload]);",

		"}",

		"",

		"export const MainThreadPayloadByMethod: Readonly<Record<string, MainThreadPayloadMapping>> =",

		"\tObject.fromEntries(MainThreadPayloadEntries);",
	]
	.join("\n");

	let LegacyLine = format!(
		"export const MainThreadLegacyWireRows: Readonly<Record<string, string>> = {};",
		JSON(&Value::Object(Derived.Legacy_Wire_Table.clone()))
	);

	let SCMLine = format!(
		"export const MainThreadSCMSurfaces: readonly string[] = {};",
		JSON(&Value::Array(
			Derived.SCM_Surfaces.iter().cloned().map(Value::String).collect()
		))
	);

	let AmbiguousLine = format!(
		"export const MainThreadAmbiguousNames: readonly string[] = {};",
		JSON(&Value::Array(
			Derived
				.Ambiguous_Names
				.iter()
				.cloned()
				.map(Value::String)
				.collect()
		))
	);

	let DriftMethodsLine = format!(
		"export const MainThreadPayloadDriftMethods: readonly string[] = {};",
		JSON(&Value::Array(
			Derived.Drift_Methods.iter().cloned().map(Value::String).collect()
		))
	);

	let OwnershipCounts = format!(
		"// Ownership counts: StockRenderer={} Mountain={} Split={} AwaitRenderer={} ReplyRoutingRequired={} AuthoredOwnershipExceptions={}",
		Derived.Stock_Count,
		Derived.Mountain_Count,
		Derived.Split_Count,
		Derived.Await_Renderer_Count,
		Derived.Reply_Routing_Count,
		Derived.Authored_Ownership_Count
	);

	let ShapeRowsLine = [
		format!(
			"export const MainThreadShapeRows: Readonly<Record<string, MainThreadShapeRow>> = {};",

			JSON(&Value::Object(Derived.Shape_Rows.clone()))
		),

		String::new(),

		format!(
			"export const MainThreadProtocolDigest: string = {};",

			JSON(&Value::String(Derived.Protocol_Digest.clone()))
		),
	]
	.join("\n");

	let PoolLine = Pool_Line(&Pool);

	let Header = [
		"// Run: Maintain Codegen MainThreadProtocol",
		"// Check: Maintain Codegen MainThreadProtocol --Check",
		"//",
		"// Source facts: Target/Knowledge.redb#Upstream.VSCodeProtocol (parsed extHost.protocol.ts)",
		"// Ownership contract derived from stock MainThread customers under Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/browser/mainThread*.ts plus explicit authored Ownership exceptions (no catch-all Split)",
		"// Authored policy: Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/Policy.rs (typed wire, payload and minimal non-inferable ownership exceptions)",
		OwnershipCounts.as_str(),
		"//",
		"// Every upstream MainThread*Shape method has one row here: wire name, explicit ownership",
		"// contract, parameter shape and declarative payload mapping. Do not add hand",
		"// rows to this file; edit the authored policy and regenerate.",
		"// MainThreadParameterShapes and MainThreadPayloadByMethod are derived at load from these rows.",
		"// MainThreadShapeRows carries every upstream MainThread* shape (including the three method-less shapes);",
		"// MainThreadProtocolDigest is the SHA-256 over the canonical MainContext method rows.",
		"/**",
		" * # Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts: generated MainThread wire, ownership, payload and shape rows",
		" *",
		" * @module Protocol/Generated/MainThreadProtocol",
		" *",
		" * ## Contract",
		" *",
		" * - Generated by Maintain Codegen MainThreadProtocol from the Rest `Upstream.VSCodeProtocol` facts, the stock MainThread customers and the authored policy; do not edit by hand.",
		" * - `MainThreadMethodRows` and `MainThreadRawMethodContracts`: one typed row per upstream `MainThread*Shape` method with wire name, owner, reply routing, parameter shape and payload mapping; `MainThreadShapeRows` carries every upstream shape, including the three method-less shapes.",
		" * - `MainThreadProtocolProvenance` records the schema, paths and row counts; `MainThreadProtocolDigest` is the SHA-256 over the canonical MainContext method rows.",
		" * - `MainThreadParameterShapes`, `MainThreadPayloadByMethod`, `MainThreadLegacyWireRows`, `MainThreadSCMSurfaces`, `MainThreadAmbiguousNames` and `MainThreadPayloadDriftMethods` are derived at load from the same rows.",
		" *",
		" * ## Limits",
		" *",
		" * - Static table only: it does not forward methods, register handlers or render payloads; Cocoon's MainContext and SkyBridgeAdapters consume these rows.",
		" * - Ownership and wire exceptions are authored in the policy; this generated file is not the place to add hand rows.",
		" */",
		"",
		"export type MainThreadOwner = \"StockRenderer\" | \"Mountain\" | \"Split\";",
		"",
		"export type MainThreadStockReply = \"None\" | \"AwaitRenderer\";",
		"",
		"export type MainThreadMountainReply = \"None\" | \"RelayResult\";",
		"",
		"export type MainThreadEventForwarding = \"None\" | \"RawOnly\" | \"MountainAndSky\" | \"RefreshRoute\";",
		"",
		"export type MainThreadSideEffect = \"None\" | \"StockOnly\" | \"MountainOnly\" | \"NonOverlapping\";",
		"",
		"export type MainThreadOrigin = \"ExtHost\" | \"MountainNative\" | \"Wind\" | \"Test\" | \"Native\" | \"Any\";",
		"",
		"export interface MainThreadRefreshRoute {",
		"\treadonly Feature: string;",
		"\treadonly SkyChannel: string;",
		"\treadonly MountainEffect: string;",
		"}",
		"",
		"export interface MainThreadProviderIDOwner {",
		"\treadonly Namespace: string;",
		"\treadonly MintedBy: \"Stock\" | \"Mountain\" | \"Sky\";",
		"\treadonly Key: string;",
		"}",
		"",
		"export interface MainThreadGuard {",
		"\treadonly Condition: \"NativeExtensionHostRPC\" | \"OriginExtHost\";",
		"\treadonly YieldTo: \"Stock\" | \"Mountain\";",
		"}",
		"",
		"export interface MainThreadParameterShape {",
		"\treadonly Name: string;",
		"\treadonly Type: string;",
		"\treadonly Optional: boolean;",
		"\treadonly Rest: boolean;",
		"}",
		"",
		"export type MainThreadPayloadMapping =",
		"\t| { readonly Kind: \"Positional\" }",
		"\t| { readonly Kind: \"Object\"; readonly Fields: Readonly<Record<string, number>> }",
		"\t| { readonly Kind: \"ShowTextDocument\" }",
		"\t| { readonly Kind: \"ChatBuffers\"; readonly ArgumentIndex: number };",
		"",
		"export interface MainThreadMethodRow {",
		"\treadonly Shape: string;",
		"\treadonly Method: string;",
		"\treadonly Wire: string;",
		"\treadonly Owner: MainThreadOwner;",
		"\treadonly Reason: string;",
		"\treadonly Parameters: readonly MainThreadParameterShape[];",
		"\treadonly TypeNames: readonly string[];",
		"\treadonly ReturnType: string;",
		"\treadonly ReturnVoid: boolean;",
		"\treadonly Event: boolean;",
		"\treadonly Register: boolean;",
		"\treadonly Payload: MainThreadPayloadMapping;",
		"\treadonly RawRelay: boolean;",
		"\treadonly MountainForward: boolean;",
		"\treadonly StockReply: MainThreadStockReply;",
		"\treadonly MountainReply: MainThreadMountainReply;",
		"\treadonly RequiresReplyRouting: boolean;",
		"\treadonly EventForwarding: MainThreadEventForwarding;",
		"\treadonly Refresh: MainThreadRefreshRoute | null;",
		"\treadonly SideEffect: MainThreadSideEffect;",
		"\treadonly ProviderIDOwner: MainThreadProviderIDOwner | null;",
		"\treadonly ObjectKey: string;",
		"\treadonly Guard: MainThreadGuard | null;",
		"\treadonly Origin: MainThreadOrigin;",
		"}",
		"",
		"export interface MainThreadRawMethodContract {",
		"\treadonly Owner: MainThreadOwner;",
		"\treadonly Shapes: readonly string[];",
		"\treadonly Ambiguous: boolean;",
		"\treadonly RawRelay: boolean;",
		"\treadonly MountainForward: boolean;",
		"\treadonly StockReply: MainThreadStockReply;",
		"\treadonly MountainReply: MainThreadMountainReply;",
		"\treadonly RequiresReplyRouting: boolean;",
		"\treadonly EventForwarding: MainThreadEventForwarding;",
		"\treadonly SideEffect: MainThreadSideEffect;",
		"\treadonly Guard: MainThreadGuard | null;",
		"\treadonly Origin: MainThreadOrigin;",
		"\treadonly Reason: string;",
		"}",
		"",
		"export interface MainThreadShapeRow {",
		"\treadonly Corroborated: boolean;",
		"\treadonly Product: boolean;",
		"\treadonly Shape: string;",
		"\treadonly State: string;",
		"\treadonly Surface: string;",
		"}",
		"",
		"export interface MainThreadProtocolProvenanceRecord {",
		"\treadonly Schema: string;",
		"\treadonly ContractSchema: string;",
		"\treadonly FactsPath: string;",
		"\treadonly PolicyPath: string;",
		"\treadonly ShapeCount: number;",
		"\treadonly ShapeRowCount: number;",
		"\treadonly MethodCount: number;",
		"\treadonly LegacyWireRowCount: number;",
		"\treadonly PayloadRowCount: number;",
		"\treadonly DriftPayloadRowCount: number;",
		"\treadonly StockOnlyRowCount: number;",
		"\treadonly MountainOwnedRowCount: number;",
		"\treadonly ExplicitSplitRowCount: number;",
		"\treadonly AwaitRendererReplyCount: number;",
		"\treadonly ReplyRoutingRequiredCount: number;",
		"\treadonly AuthoredOwnershipExceptionCount: number;",
		"\treadonly RefreshRouteCount: number;",
		"\treadonly RawMethodContractCount: number;",
		"\treadonly AmbiguousRawMethodCount: number;",
		"}",
		"",
		ProvenanceLine.as_str(),
		"",
		PoolLine.as_str(),
		"",
		RowsLine.as_str(),
		"",
		RawContractsLine.as_str(),
		"",
		ShapeRowsLine.as_str(),
		"",
		MethodTableLine.as_str(),
		"",
		LegacyPayloadAliasesLine.as_str(),
		"",
		ParameterShapesLine.as_str(),
		"",
		PayloadLine.as_str(),
		"",
		LegacyLine.as_str(),
		"",
		SCMLine.as_str(),
		"",
		AmbiguousLine.as_str(),
		"",
		DriftMethodsLine.as_str(),
		"",
	];

	Header.join("\n")
}

use serde_json::{Value, json};

use crate::MainThreadProtocol::{
	Derive::Output::Struct as Derived,
	Render::{
		JSON::Fn as JSON,
		Pool::{
			Build::Fn as Build_Pool,
			Line::Fn as Pool_Line,
			Row::{
				Method::Fn as Method_Row_Positional,
				RawContract::Fn as Raw_Contract_Positional,
			},
		},
	},
};
