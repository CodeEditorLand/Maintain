//! # GeneratorRegistry::Emission::Emission_Exemptions: committed emission exemption rows
//!
//! ## Contract
//!
//! - `Fn`: committed emission exemption rows.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Emission`; the parent owns the shared contract.

/// Typed exemptions of non-source emission pattern occurrences. Every entry
/// names a registered ledger source and must match at least one occurrence in
/// that source; exempt sources are still scanned and counted.
pub fn Fn() -> &'static [Emission_Exemption] {
	static ROWS: &[Emission_Exemption] = &[
		Emission_Exemption {
			Source: "Element/Maintain/CodegenReverse/Source/Reverse/Fn.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal and validation message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Mountain/Composition/Configuration/Source/Fact/Commands/Fn.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Mountain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenDTO/Source/Generator/DTO/Fn.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/Fn.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Validation and refusal message text.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenProtocol/Source/Protocol/Fn.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Fn.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenEndpoint/Source/Endpoint.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenEndpoint/Source/Endpoint.rs",

			Pattern: Emission_Pattern::Find,

			Kind: Emission_Kind::RowLookup,

			Reason: "Row-field lookup in generated endpoint data.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",

			Pattern: Emission_Pattern::Find,

			Kind: Emission_Kind::RowLookup,

			Reason: "Row-field lookup over bridge rows.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenEnvironmentRegistry/Source/EnvironmentRegistry.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text; projection bytes live in Hosted::Environment::Render.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenURISchemeRegistry/Source/URISchemeRegistry.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenURISchemeRegistry/Source/URISchemeRegistry.rs",

			Pattern: Emission_Pattern::Find,

			Kind: Emission_Kind::RowLookup,

			Reason: "Row-field lookup in generated URI scheme data.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenTerminalRegistry/Source/TerminalRegistry.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenTerminalRegistry/Source/TerminalRegistry.rs",

			Pattern: Emission_Pattern::Find,

			Kind: Emission_Kind::RowLookup,

			Reason: "Row-field lookup in generated terminal data.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Pattern: Emission_Pattern::Find,

			Kind: Emission_Kind::RowLookup,

			Reason: "Row-field lookup over converter rows.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenPathLayout/Source/PathLayout.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenRoute/Source/Route.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenWindBridge/Source/WindBridge.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenFramework/Source/Framework.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-115",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenIdentity/Source/Identity/BuildInfo/Emit.rs",

			Pattern: Emission_Pattern::Find,

			Kind: Emission_Kind::Config,

			Reason: "tauri.conf.json version splice scans an authored JSON config document, not generated source.",

			Owner: "Maintain",

			Task: "task-152",
		},
		Emission_Exemption {
			Source: "Element/Maintain/CodegenFramework/Source/AlembicRegister.rs",

			Pattern: Emission_Pattern::Replace,

			Kind: Emission_Kind::Doc,

			Reason: "Markdown table cell escaping in the generated Alembic Register document (non-source report text).",

			Owner: "Maintain",

			Task: "task-152",
		},
		Emission_Exemption {
			Source: "Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal messages and generated projection labels only.",

			Owner: "Maintain",

			Task: "task-119",
		},
		Emission_Exemption {
			Source: "Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge/Policy.rs",

			Pattern: Emission_Pattern::Fmt,

			Kind: Emission_Kind::RefusalText,

			Reason: "Refusal message text only.",

			Owner: "Maintain",

			Task: "task-119",
		},
	];

	ROWS
}

use crate::Emission::Emission_Exemption::Struct as Emission_Exemption;
use crate::Emission::Emission_Kind::Enum as Emission_Kind;
use crate::Emission::Emission_Pattern::Enum as Emission_Pattern;
