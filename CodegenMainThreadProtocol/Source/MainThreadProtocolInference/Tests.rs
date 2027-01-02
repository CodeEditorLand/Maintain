//! # CodegenMainThreadProtocol::MainThreadProtocolInference::Tests: unit tests for inference parsing and derivation
//!
//! ## Contract
//!
//! - Preserves the former inline `mod Tests` cases verbatim with explicit leaf imports.
//!
//! ## Limits
//!
//! - Test-only leaf; covers parsing, tokens, shapes, payload parameters and `InferWithIndex`.

use crate::MainThreadProtocol::Policy as ProtocolPolicy;
use super::InferWithIndex::Fn as InferWithIndex;
use super::MountainIndex::Struct as MountainIndex;
use super::Params::Fn as Params;
use super::ParseMountainSources::Fn as ParseMountainSources;
use super::ShapeMethods::Fn as ShapeMethods;
use super::SplitCamel::Fn as SplitCamel;
use super::TokensMatch::Fn as TokensMatch;
use super::WireOrigin::Enum as WireOrigin;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};


fn SampleMountain() -> MountainIndex {
	let Texts:Vec<(String, String)> = vec![
		(
			"element/mountain/configurations/source/track/effect/createeffectforrequest/example/createeffect.rs".to_string(),

			"pub fn Fn(MethodName:&str) {\n\tmatch MethodName {\n\t\t// MainThreadExampleShape.$show and the canonical wire name.\n\t\t\"UserInterface.Show\" | \"show\" => {}\n\t\t\"example.register\" | \"registerThing\" => {}\n\t\t\"$example:create\" | \"createThing\" => {}\n\t}\n}\n".to_string(),
		),

		(
			"element/mountain/configurations/source/rpc/cocoon/cocoonservice/protocol/genericrequest/dispatcher/routes.rs".to_string(),

			"(\"example.register\", Route::ExampleRegister),\n(\"example.create\", Route::ExampleCreate),\n".to_string(),
		),
	];

	ParseMountainSources(&Texts)
}

fn EmptyPolicy() -> ProtocolPolicy::MainThreadProtocolPolicy {
	ProtocolPolicy::MainThreadProtocolPolicy {
		WireDerivation: ProtocolPolicy::WireDerivation {
			SCMSurfaces: &[],

			AmbiguousNames: &[],

			WireOverrides: &[],

			LegacyWireRows: &[],

			DefaultRule: ProtocolPolicy::DefaultWireRule,
		},

		Ownership: ProtocolPolicy::Ownership {
			Exceptions: &[],

			RefreshRoutes: &[],

			RawMethodContracts: &[],
		},

		PayloadShapes: &[],
	}
}

fn Sample_Method(
	Owner: &str,

	Method: &str,

	Params: Vec<(&str, &str, bool)>,

	Return: &str,
) -> Store::Upstream::VSCodeProtocolMethod::Type {
	Store::Upstream::VSCodeProtocolMethod::Type {
		Owner: Owner.to_string(),

		OwnerKind: "Shape".to_string(),

		Method: Method.to_string(),

		Channel: Owner.to_string(),

		Params: Params
			.into_iter()
			.map(|(Name, Type, Optional)| {
				Store::Upstream::VSCodeProtocolMethod::VSCodeProtocolParam {
					Name: Name.to_string(),
					Type: Type.to_string(),
					Optional,
					Rest: false,
				}
			})
			.collect(),

		ParamTypes: Vec::new(),

		Return: Return.to_string(),

		ReturnNames: Vec::new(),

		ReturnOptionalThenable: false,

		ReturnVoid: Return == "void",

		TypeParams: Vec::new(),

		Event: false,

		Register: false,
	}
}

fn Sample_Shape(
	Name: &str,

	Methods: &[&str],
) -> Store::Upstream::VSCodeProtocolShape::Type {
	Store::Upstream::VSCodeProtocolShape::Type {
		Name: Name.to_string(),

		Extends: Vec::new(),

		Methods: Methods.iter().map(|Each| Each.to_string()).collect(),
	}
}

fn SampleFacts() -> Store::Upstream::VSCodeProtocol::Fact {
	Store::Upstream::VSCodeProtocol::Fact {
		Channels: Vec::new(),

		Shapes: vec![
			Sample_Shape(
				"MainThreadExampleShape",
				&["$show", "$registerThing", "$createThing", "$saveAll"],
			),
			Sample_Shape(
				"MainThreadFileSystemShape",
				&["$delete", "$writeFile"],
			),
			Sample_Shape(
				"MainThreadLanguageModelsShape",
				&["$tryStartChatRequest"],
			),
		],

		Methods: vec![
			Sample_Method(
				"MainThreadExampleShape",
				"$show",
				vec![],
				"void",
			),
			Sample_Method(
				"MainThreadExampleShape",
				"$registerThing",
				vec![("id", "string", false)],
				"void",
			),
			Sample_Method(
				"MainThreadExampleShape",
				"$createThing",
				vec![],
				"void",
			),
			Sample_Method(
				"MainThreadExampleShape",
				"$saveAll",
				vec![("includeUntitled", "boolean", true)],
				"Promise<boolean>",
			),
			Sample_Method(
				"MainThreadFileSystemShape",
				"$delete",
				vec![
					("resource", "UriComponents", false),
					("opts", "files.IFileDeleteOptions", false),
				],
				"Promise<void>",
			),
			Sample_Method(
				"MainThreadFileSystemShape",
				"$writeFile",
				vec![
					("resource", "UriComponents", false),
					("content", "VSBuffer", false),
				],
				"Promise<void>",
			),
			Sample_Method(
				"MainThreadLanguageModelsShape",
				"$tryStartChatRequest",
				vec![
					("extension", "ExtensionIdentifier", false),
					("modelIdentifier", "string", false),
					("requestId", "number", false),
					(
						"messages",
						"SerializableObjectWithBuffers<IChatMessage[]>",
						false,
					),
				],
				"Promise<void>",
			),
		],

		Aliases: Vec::new(),

		ProxyOrder: Vec::new(),

		Proxies: Vec::new(),

		Inventory: Store::Upstream::VSCodeProtocolInventory::Type {
			Key: "protocol".to_string(),

			Shapes: 3,

			ShapeNames: Vec::new(),

			ShapeMethods: BBTreeMap::new(),

			DollarMethods: 0,

			RegisterMethods: 0,

			ProxyIdentifiers: 0,
		},
	}
}

#[test]
fn SplitCamel_Splits_Camel_Case() {
	assert_eq!(SplitCamel("setViewBadge"), vec!["set", "view", "badge"]);

	assert!(TokensMatch("$setWebviewViewBadge", "webview.setViewBadge"));

	assert!(TokensMatch(
		"$registerWebviewViewProvider",
		"webview.registerView"
	));
}

#[test]
fn Unique_Mountain_Candidate_Is_Inferred() {
	let Index = SampleMountain();

	let Facts = SampleFacts();

	let Policy = ProtocolPolicy::MainThreadProtocolPolicy {
		WireDerivation: ProtocolPolicy::WireDerivation {
			WireOverrides: &[ProtocolPolicy::WireOverride {
				Key: "MainThreadExampleShape/$show",

				Wire: "UserInterface.Show",

				Reason: "test",

				Provenance: None,
			}],

			..EmptyPolicy().WireDerivation
		},

		..EmptyPolicy()
	};

	let Result = InferWithIndex(&Facts, &Policy, &Index)
		.expect("inference succeeds");

	assert_eq!(
		Result.WireByKey.get("MainThreadExampleShape/$show"),
		Some(&"UserInterface.Show".to_string())
	);

	assert!(matches!(
		Result.WireOrigins.get("MainThreadExampleShape/$show"),
		Some(WireOrigin::Mountain { .. })
	));

	assert!(Result.InferredWireCount >= 1);
}

#[test]
fn Stale_Wire_Override_Is_Rejected() {
	let Index = SampleMountain();

	let Facts = SampleFacts();

	let Policy = ProtocolPolicy::MainThreadProtocolPolicy {
		WireDerivation: ProtocolPolicy::WireDerivation {
			WireOverrides: &[ProtocolPolicy::WireOverride {
				Key: "MainThreadExampleShape/$show",

				Wire: "UserInterface.Removed",

				Reason: "test",

				Provenance: None,
			}],

			..EmptyPolicy().WireDerivation
		},

		..EmptyPolicy()
	};

	assert!(
		InferWithIndex(&Facts, &Policy, &Index)
			.expect_err("stale wire must fail")
			.contains("stale wire")
	);
}

#[test]
fn Payload_Types_And_Mountain_Readers_Are_Inferred() {
	let Index = ParseMountainSources(&[(
		"element/mountain/configurations/source/track/effect/createeffectforrequest/filesystem/createeffect.rs".to_string(),

		"fn Fn() { let _ = Params.get(\"options\"); let _ = Params.get(\"includeUntitled\"); }\n".to_string(),
	)]);

	let Facts = SampleFacts();

	let Policy = EmptyPolicy();

	let Result = InferWithIndex(&Facts, &Policy, &Index)
		.expect("inference succeeds");

	assert_eq!(
		Result
			.PayloadByKey
			.get("MainThreadLanguageModelsShape/$tryStartChatRequest"),
		Some(&json!({"Kind": "ChatBuffers", "ArgumentIndex": 3}))
	);

	assert_eq!(
		Result.PayloadByKey.get("MainThreadFileSystemShape/$delete"),
		Some(
			&json!({"Kind": "Object", "Fields": {"uri": 0, "path": 0, "options": 1}})
		)
	);

	assert!(
		Result
			.PayloadByKey
			.get("MainThreadFileSystemShape/$writeFile")
			.is_none()
	);
}

#[test]
fn Out_Of_Range_Payload_Without_Flag_Is_Rejected() {
	let Index = ParseMountainSources(&[]);

	let Facts = SampleFacts();

	let Policy = ProtocolPolicy::MainThreadProtocolPolicy {
		PayloadShapes: &[ProtocolPolicy::PayloadShape {
			Method: "$delete",

			Kind: ProtocolPolicy::PayloadKind::Object(&[("options", 5)]),

			Legacy: false,

			AliasOf: "",

			AllowOutOfRangeArguments: false,

			Reason: "test",

			Provenance: None,
		}],

		..EmptyPolicy()
	};

	assert!(
		InferWithIndex(&Facts, &Policy, &Index)
			.expect_err("out-of-range payload must fail")
			.contains("references argument 5")
	);
}
