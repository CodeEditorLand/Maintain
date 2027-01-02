//! # GeneratorRegistry::Generator::Generators: committed generator rows
//!
//! ## Contract
//!
//! - `Fn`: committed generator rows; rows whose only renderer is their `Source`
//!   have their `Renderers` slice computed from `Source` by the owner resolver.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Generator`; the parent owns the shared contract.

/// Every `Generators[]` row in committed ledger order.
pub fn Fn() -> &'static [Generator] {
	static ROWS: &[Generator] = &[
		Generator {
			ID: "Maintain.Codegen.Product",

			Owner: "Maintain",

			Producer: "Maintain Codegen Product",

			Source: "Element/Maintain/CodegenProduct/Source/Product.rs",

			Version: "1.0.0",

			Schema: "Land.Product/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Product",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &[
				"Element/Sky/Public/product.json",
				".env.Land",
				".env.Land.Production",
				".env.Land.Node",
				".env.Land.Extensions",
				".env.Land.Telemetry",
				".env.Land.Diagnostics",
				".env.Land.Bundled",
				".env.Land.Shim",
				".env.Land.Production.Node",
				".env.Land.Production.Extensions",
				".env.Land.Production.Telemetry",
				".env.Land.Production.Diagnostics",
				".env.Land.Production.Bundled",
				".env.Land.Production.Shim",
				"Product* environment variables",
				"Dependency/Microsoft/Dependency/Editor/extensions/*/package.json",
				"Dependency/Microsoft/Dependency/Editor/product.json",
				"Element/Rest/Target/Microsoft/VSCode/extensions/*/package.json",
				"Element/Rest/Configuration/Source/Exclude/Family.rs",
				"Element/Common/Configuration/Source/Runtime/Environment/Keys/Caller.rs",
				"Element/Rest/Configuration/Source/Bundle/Manifest/Schema.rs",
				"Element/Rest/Configuration/Source/Bundle/Manifest/Model/Manifest.rs",
				"Element/Rest/Configuration/Source/Bundle/Manifest/Model/Runtime.rs",
				"Element/Rest/Configuration/Source/Bundle/Manifest/Constants/Manifest_Schema.rs",
				"Element/Common/Configuration/Source/Bundle/Manifest/Model/File.rs",
			],

			Outputs: &[
				"Element/Sky/Public/product.json",
				"Element/Common/TypeScript/Generated/RestBundle.ts",
			],

			Renderer: "JSON",


			Gate: "CodegenCheck",

			Verb: "Product",

			Renderers: &[
				"Element/Maintain/CodegenProduct/Source/Product.rs",
				"Element/Rest/Configuration/Source/Bundle/Manifest/Schema.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},
		Generator {
			ID: "Maintain.Codegen.Identity",

			Owner: "Maintain",

			Producer: "Maintain Codegen Identity",

			Source: "Element/Maintain/CodegenIdentity/Source/Identity/Fn.rs",

			Version: "1.0.1",

			Schema: "Land.Codegen.Identity/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Identity",

			Policy: "Mixed",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &[
				"Element/Sky/Public/product.json",
				"Element/Maintain/CodegenIdentity/Source/ProductIdentity.ts",
				"Element/Common/Configuration/Source/Runtime/Environment/Keys/Caller.rs",
				".env.Land",
				".env.Land.Production",
				".env.Land.Node",
				".env.Land.Extensions",
				".env.Land.Telemetry",
				".env.Land.Diagnostics",
				".env.Land.Bundled",
				".env.Land.Shim",
				".env.Land.Production.Node",
				".env.Land.Production.Extensions",
				".env.Land.Production.Telemetry",
				".env.Land.Production.Diagnostics",
				".env.Land.Production.Bundled",
				".env.Land.Production.Shim",
				"Target/Knowledge.redb#Contract.Command",
				"Target/Knowledge.redb#Inventory.Menu",
				"Target/Knowledge.redb#Inventory.Keybinding",
				"Target/Knowledge.redb#Upstream.Contribution",
				"Element/Mountain/Configuration/LanguageAssociations.json",
				"Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/SyntaxHighlighting/Languages.rs",
				"Element/Mountain/tauri.conf.json",
				"LandBuildDate/LandBuildKind/LandBuildPlatform/LandBuildFeatures environment variables",
			],

			Outputs: &[
				"Element/Common/TypeScript/Generated/ProductIdentity.ts",
				"Element/Common/TypeScript/Generated/ProductIdentity/Constants.ts",
				"Element/Common/Configuration/Source/Generated/ProductIdentity.rs",
				"Element/Common/Configuration/Source/Generated/BuildInfo.rs",
				"Element/Common/TypeScript/Generated/BuildInfo.ts",
				"Documentation/Generated/BuildInfo.md",
				"Element/Mountain/tauri.conf.json",
				"Element/Common/Configuration/Source/Generated/IdentifierVocabulary.rs",
				"Element/Common/Configuration/Source/Generated/ContextKey.rs",
				"Element/Common/TypeScript/Generated/ContextKey.ts",
				"Target/Knowledge.redb#DerivedIdentifierVocabulary",
				"Element/Mountain/Target/release/product.json",
				"Element/Mountain/Target/debug/product.json",
				"Element/Sky/Target/product.json",
				"Target/release/product.json",
				"Target/debug/product.json",
			],

			Renderer: "tsrs",


			Gate: "CodegenCheck",

			Verb: "Identity",

			Renderers: &[
				"Element/Maintain/CodegenIdentity/Source/Identity/Fn.rs",
				"Element/Maintain/CodegenIdentity/Source/Identity/Vocabulary/Render.rs",
				"Element/Maintain/CodegenIdentity/Source/Identity/Render/Render.rs",
				"Element/Maintain/CodegenIdentity/Source/Identity/Render/Rust.rs",
				"Element/Maintain/CodegenIdentity/Source/Identity/Render/Pretty.rs",
				"Element/Maintain/CodegenIdentity/Source/Identity/Render/Constant.rs",
				"Element/Maintain/CodegenIdentity/Source/Identity/BuildInfo/Emit.rs",
				"Substrate/Identity/Source/BuildInfo/Render/Rust.rs",
				"Substrate/Identity/Source/BuildInfo/Render/TypeScript.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Codegen.Sync",

			Owner: "Maintain",

			Producer: "Maintain Codegen Sync",

			Source: "Element/Maintain/CodegenSync/Source/Sync.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Sync/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Sync",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &[
				"Target/Knowledge.redb#Contract.Channel",
				"Target/Knowledge.redb#Contract.Schema",
				"Target/Knowledge.redb#DerivedProtocol",
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Router.rs",
				"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericNotification/Dispatcher.rs",
				"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Secrets/CreateEffect.rs",
				"Element/Common/Configuration/Source/IPC/Descriptor/Row.rs",
				"Element/Common/Configuration/Source/IPC/Descriptor/Table.rs",
				"Element/Common/Configuration/Source/IPC/Descriptor/Validate.rs",
				"Element/Common/Configuration/Source/IPC/Descriptor/Macro.rs",
				"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
				"Element/Common/Configuration/Source/Communication/Telemetry/Configuration/Defaults/Default_Pipe.rs",
				"Substrate/Store/Source/Foundation/Vocabulary.rs",
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers",
				"Element/Mountain/Configuration/Source",
				"Element/Sky/Source/Export.ts",
				"Element/Sky/Source/Function",
				"Element/Sky/Source/Shell",
				"Element/Sky/Source/Types",
				"Element/Sky/Source/Workbench",
				"Element/Sky/Source/env.d.ts",
				"Element/Sky/Source/pages",
				"Element/Vine/Configuration/Source",
				"Element/Maintain/CodegenSync/Source/Sync/SkyChannels.ts",
				"Element/Maintain/CodegenSync/Source/Sync/ChannelEvent.ts",
				"Element/Maintain/DeriveChannel/Source/Sync/ChannelRouteMap.ts",
				"Element/Maintain/CodegenSync/Source/Sync/Defines.ts",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.rs",
				"Element/Sky/Source/Function/Generated/SkyChannels.ts",
				"Element/Wind/Source/IPC/SkyEvent.ts",
				"Element/Wind/Source/IPC/Channel.ts",
				"Element/Wind/Source/IPC/Channel.Constants.ts",
				"Element/Wind/Source/IPC/Channel.Table.ts",
				"Element/Wind/Source/IPC/Generated/ChannelEvent.ts",
				"Element/Wind/Source/IPC/ChannelRouteMap.ts",
				"Element/Wind/Source/Configuration/Defines.ts",
				"Element/Mountain/Configuration/Source/IPC/Generated/DiscardVocabulary.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority/Priority.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Alias.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Predicate.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Tier.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Swallow.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/StockChannel.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/DisabledWire.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Pinned.rs",
				"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/FileRows.rs",
				"Element/Mountain/Configuration/Source/IPC/CommandDescriptor/DomainRows.rs",
			],

			Renderer: "tsrs",


			Gate: "CodegenCheck",

			Verb: "Sync",

			Renderers: &[
				"Element/Maintain/CodegenSync/Source/Sync.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Mirror/Render.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Vocabulary/WireOwner/Render.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Vocabulary/Handler/Render.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Vocabulary/Discard/Render.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Vocabulary/Define/Render.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Registry/Channel/Render.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Registry/ChannelEvent/Render.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Registry/SkyChannel/Render.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Registry/Carrier.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Registry/Carrier/Channel.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Registry/Carrier/SkyEvent.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Registry/Carrier/Priority.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Registry/Carrier/Route.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Registry/Carrier/Commands.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Registry/Carrier/Text.rs",
				"Element/Maintain/CodegenSync/Source/Sync/Registry/Carrier/Fn.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Codegen.Contract",

			Owner: "Maintain",

			Producer: "Maintain",

			Source: "Element/Maintain/CodegenEngine/Source/Engine/Contract.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Contract/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Contract",

			Policy: "Mixed",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &[
				"Dependency/Microsoft/Dependency/Editor/src/vs/platform/files/common/diskFileSystemProviderClient.ts",
			],

			Outputs: &[
				"Target/Knowledge/Plan/IPC.redb",
				"Target/Knowledge/Plan/IPCStat.ts",
				"Element/Wind/Source/Service/Generated/IPCStat.ts",
			],

			Renderer: "tsrs",


			Gate: "CodegenCheck",

			Verb: "Contract",

			Renderers: &[
				"Element/Maintain/CodegenEngine/Source/Engine/Contract.rs",
				"Element/Maintain/CodegenContract/Source/Contract/Render.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Codegen.Tier",

			Owner: "Maintain",

			Producer: "Maintain Codegen Tier",

			Source: "Element/Maintain/CodegenTier/Source/Output/Tier.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Tier/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Tier",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &[
				"Element/Maintain/CodegenTier/Source/Tier.ts",
				"Element/Maintain/FeatureCore/Source/Registry.rs",
			],

			Outputs: &["Element/Wind/Source/Utility/Tier.ts"],

			Renderer: "tsrs",


			Gate: "CodegenCheck",

			Verb: "Tier",

			Renderers: &[
				"Element/Maintain/CodegenTier/Source/Output/Tier.rs",
				"Element/Maintain/CodegenTier/Source/Output/Tier/Render.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},
		Generator {
			ID: "Maintain.Codegen.DirectoryFence",

			Owner: "Maintain",

			Producer: "Maintain Codegen DirectoryFence",

			Source: "Element/Maintain/CodegenDirectoryFence/Source/DirectoryFence/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.DirectoryFence/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen DirectoryFence",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Element/Maintain/Runtime/Source/Runtime/Walk/Skip/Build.rs",
				"Element/Maintain/Runtime/Source/Runtime/Walk/Skip/Dependency.rs",
				"Element/Maintain/Runtime/Source/Runtime/Walk/Skip/Generated.rs",
				"Element/Maintain/Runtime/Source/Runtime/Walk/Skip/Cache.rs",
			],

			Outputs: &[
				"Element/Maintain/Configuration/Source/Gate/Shell/Skip.rs",
				"Element/Maintain/RunWatcher/Source/Skip.rs",
				"Element/Exchange/Configuration/Source/Atlas/Skip.rs",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "DirectoryFence",

			Renderers: &[
				"Element/Maintain/CodegenDirectoryFence/Source/DirectoryFence/Fn.rs",
				"Element/Maintain/CodegenDirectoryFence/Source/DirectoryFence/Render.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Codegen.Reverse",

			Owner: "Maintain",

			Producer: "Maintain Codegen Reverse",

			Source: "Element/Maintain/CodegenReverse/Source/Reverse/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Reverse/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Reverse",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &[
				"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts (authored sections)",
				"Element/Mountain/Configuration/Source",
				"Target/Knowledge.redb#Contract.Proxy",
				"Target/Knowledge.redb#Contract.Schema",
			],

			Outputs: &[
				"Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts",
				"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts#RouteFacts",
				"Element/Cocoon/Source/Protocol/Generated/ReverseAdapters.ts",
				"Element/Cocoon/Source/Protocol/Generated/ReverseProtocol.ts",
			],

			Renderer: "tsrs",


			Gate: "CodegenCheck",

			Verb: "Reverse",

			Renderers: &[
				"Element/Maintain/CodegenReverse/Source/Reverse/Fn.rs",
				"Element/Maintain/CodegenReverse/Source/Reverse/Render.rs",
				"Element/Maintain/CodegenReverse/Source/Reverse/RenderAdapters.rs",
				"Element/Maintain/CodegenReverse/Source/Reverse/RenderProtocol.rs",
				"Element/Maintain/CodegenReverse/Source/Reverse/RenderPolicy.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},
		Generator {
			ID: "Maintain.Codegen.Services",

			Owner: "Maintain",

			Producer: "Maintain Codegen Services",

			Source: "Element/Maintain/CodegenServices/Source/Services/Run.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Services/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Services",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &[
				"Element/Maintain/CodegenServices/Source/Services/Record/Manifest.rs",
				"Element/Maintain/CodegenServices/Source/Services/Record/Manifest",
				"Target/Knowledge.redb#Contract.Service",
				"Target/Knowledge.redb#Contract.Schema",
			],

			Outputs: &[
				"Element/Sky/Source/Function/Sky/Bridge/Services.d.ts",
				"Element/Sky/Source/Function/Sky/Bridge/Services.Registry.ts",
				"Element/Sky/Source/Function/Sky/Bridge/Services.Table.ts",
			],

			Renderer: "tsrs",


			Gate: "CodegenCheck",

			Verb: "Services",

			Renderers: &[
				"Element/Maintain/CodegenServices/Source/Services/Run.rs",
				"Element/Maintain/CodegenServices/Source/Services/Render.rs",
				"Element/Maintain/CodegenServices/Source/Services/Registry/RenderTypeScript.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Codegen.Transport",

			Owner: "Maintain",

			Producer: "Maintain Codegen Transport",

			Source: "Element/Maintain/CodegenTransport/Source/Output/Transport.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Transport/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Transport",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &[
				"Target/Knowledge.redb#Contract.Channel",
				"Target/Knowledge.redb#Contract.Command",
				"Target/Knowledge.redb#Contract.Proxy",
				"Target/Knowledge.redb#Contract.Schema",
				"Target/Knowledge.redb#Contract.Service",
				"Target/Knowledge.redb#Inventory.Surface",
				"Target/Knowledge.redb#Lifecycle.Event",
				"Target/Knowledge.redb#Upstream.EffectClaim",
				"Target/Knowledge.redb#Upstream.EffectClaimSnapshot",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Alias.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Predicate.rs",
				"Target/Knowledge.redb#DerivedProtocol",
				"Target/Knowledge.redb#DerivedMainThreadProtocol",
				"Target/Knowledge.redb#DerivedIdentifierVocabulary",
				"Element/Common/Configuration/Source/Domain/Route/Presets",
				"Element/Common/Configuration/Source/Domain/Route/Profiles.rs",
				"Element/Common/Configuration/Source/Domain/Route/Overlays.rs",
				"Element/Mountain/Configuration/Source/ExtHostRPC",
				"Element/Mountain/Configuration/Source/Tile/Registry/Tiles.rs",
				"Element/Mountain/Configuration/Source/VSCodeAPI",
				"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.rs",
				"Element/Mountain/Configuration/Source/IPC/ChannelServer/Registry/Channels.rs",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Transport/Manifest.rs",
				"Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs",
				"Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts",
				"Element/Common/Configuration/Source/Generated/TypeDescriptorCatalog.rs",
			],

			Renderer: "tsrs",


			Gate: "CodegenCheck",

			Verb: "Transport",

			Renderers: &[
				"Element/Maintain/CodegenTransport/Source/Output/Transport.rs",
				"Element/Maintain/CodegenTransport/Source/Output/Transport/Rust/RenderRust.rs",
				"Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor.rs",
				"Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceGraph.rs",
				"Element/Maintain/DeriveTransport/Source/Transport/Project/Process.rs",
				"Element/Maintain/DeriveTransport/Source/Transport/Project/TypeShape.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Functionality",

			Owner: "Maintain",

			Producer: "Maintain Functionality",

			Source: "Element/Maintain/Configuration/Source/Derivation/Functionality.rs",

			Version: "functionality/1",

			Schema: "Land.Derived.FunctionalityRegistry/2",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Derivations Emit --Only Maintain.Functionality",

			Policy: "Mixed",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Element/Maintain/Configuration/Source/Functionality.rs",
				"Element/Maintain/Configuration/Source/Functionality",
				"Element/Maintain/Configuration/Source/Derivation/Functionality.rs",
				"Element/Maintain/Configuration/Source/Derivation/Functionality/Projection.rs",
				"Element/Maintain/GeneratorRegistry/Source",
				"Element/Maintain/Configuration/Source/Registry.rs",
				"Element/Maintain/Configuration/Source/Registry",
				"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				"Element/Maintain/VerificationMatrix/Source/Registry.rs",
				"Substrate/Carrier/Source/FunctionalityModel.rs",
				"Substrate/Carrier/Source/ContractModel.rs",
			],

			Outputs: &[
				"Element/Maintain/Configuration/Generated/FunctionalityRegistry.rs",
				"Element/Maintain/Configuration/Generated/FunctionalityRegistry.ts",
			],

			Renderer: "quote!",


			Gate: "derivations",

			Verb: "",

			Renderers: &[
				"Element/Maintain/Configuration/Source/Derivation/Functionality/Projection.rs",
				"Element/Maintain/Configuration/Source/Derivation/Functionality.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.GroveAPIBridge",

			Owner: "Maintain",

			Producer: "Maintain GroveAPIBridge",

			Source: "Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge.rs",

			Version: "grove-api-bridge/1",

			Schema: "Land.Derived.GroveAPIBridgeRows/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Derivations Emit --Only Maintain.GroveAPIBridge",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Target/Knowledge.redb#Upstream.VSCodeDTSSurface",
				"Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge.rs",
				"Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge/Policy.rs",
			],

			Outputs: &[
				"Element/Grove/Configuration/Generated/BuiltinMethods.rs",
			],

			Renderer: "Quote",


			Gate: "derivations",

			Verb: "",

			Renderers: &[
				"Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge.rs",
				"Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge/Policy.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Build.Mountain.Environment",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Config/Environment.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Environment/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "DirectiveOnly",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &[
				"Resolved .env.Land* environment",
				"Discovered environment keys",
				".env.Land",
				".env.Land.Production",
				".env.Land.Node",
				".env.Land.Extensions",
				".env.Land.Telemetry",
				".env.Land.Diagnostics",
				".env.Land.Bundled",
				".env.Land.Shim",
				".env.Land.Production.Node",
				".env.Land.Production.Extensions",
				".env.Land.Production.Telemetry",
				".env.Land.Production.Diagnostics",
				".env.Land.Production.Bundled",
				".env.Land.Production.Shim",
				"Element/Common/Configuration/Source/Runtime/Environment/Keys/Caller.rs",
				"Substrate/Compositional/Source/Environment.md",
			],

			Outputs: &[],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "",

			Renderers: &[],

			Mechanism: Mechanism::Config,

			Language: Language::Other,
		},
		Generator {
			ID: "Maintain.Build.Mountain.EditorModel",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Model.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.EditorModel/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &[
				"Target/Knowledge.redb#Build.Plan.Editor",
				"Element/Mountain/Lower/Configuration/Source",
				"Element/Mountain/Composition/Configuration/Source/Model/Header/EditorModel.md",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/EditorModel.rs",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "",

			Renderers: &[],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Build.Mountain.TrackModel",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Model.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.TrackModel/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &[
				"Element/Mountain/Lower/Configuration/Source",
				"Element/Mountain/Configuration/Source",
				"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
				"Element/Mountain/Composition/Configuration/Source/Model/Header/TrackModel.md",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/TrackModel.rs",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "",

			Renderers: &[],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Build.Mountain.Cfg",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Config/Cfg.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Cfg/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "DirectiveOnly",

			Certificate_Policy: "DirectiveOnly",

			Status: "Legacy",


			Inputs: &[
				"Target/Knowledge.redb#Contract.Selection",
				"Target/Knowledge.redb#Contract.Capability",
				"Target/Knowledge.redb#Contract.Composition",
				"Target/Knowledge.redb#Contract.Route",
				"Target/Knowledge.redb#Flow.Rail",
				"Target/Knowledge.redb#Projection.Subscription",
				"Substrate/Store/Source/Contract/Capability/Defaults_Decl.rs",
				"Substrate/Store/Source/Contract/Composition/Defaults_Decl.rs",
				"Substrate/Store/Source/Contract/Constraint/Defaults_Decl.rs",
				"Substrate/Store/Source/Contract/Selection/Defaults_Decl.rs",
			],

			Outputs: &[],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "",

			Renderers: &[],

			Mechanism: Mechanism::Config,

			Language: Language::Other,
		},
		Generator {
			ID: "Maintain.Build.Mountain.Agent",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Fact/Agent/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Agent/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &[
				"Target/Knowledge.redb#Upstream.PromptLocation",
				"Element/Common/Configuration/Source/Domain/Agent/Directory/Table/Rules.rs",
				"Element/Common/Configuration/Source/Domain/Agent/Directory/Table/Extras.rs",
				"Element/Common/Configuration/Source/Domain/Agent/Directory/Table/Origin_Extras.rs",
				"Element/Common/Configuration/Source/Domain/Agent/Directory/Toggle/Toggle_MCP.rs",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/AgentDirectories.rs",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "",

			Renderers: &[],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Build.Mountain.Constants",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Fact/Constants/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Constants/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &["Target/Knowledge.redb#Upstream.Constant"],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/Constants.rs",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "",

			Renderers: &[],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Build.Mountain.TauriConfig",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Fact/TauriConfig/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.TauriConfig/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &["Target/Knowledge.redb#Upstream.TauriConfig"],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/TauriConfig.rs",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "",

			Renderers: &[],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Build.Mountain.Lifecycle",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Fact/Lifecycle/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Lifecycle/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &["Target/Knowledge.redb#Upstream.LifecyclePhase"],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/Lifecycle.rs",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "",

			Renderers: &[],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Build.Mountain.ExpandedRegistries",

			Owner: "Maintain",

			Producer: "Model from Knowledge.redb",

			Source: "Element/Mountain/Composition/Configuration/Source/Registry.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.ExpandedRegistries/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &[
				"Target/Knowledge.redb#Contract.Command",
				"Target/Knowledge.redb#Lifecycle.Terminal",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/Terminals.rs",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "",

			Renderers: &[],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Build.Mountain.Registries",

			Owner: "Maintain",

			Producer: "Model from Knowledge.redb",

			Source: "Element/Mountain/Composition/Configuration/Source/Registry.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Registries/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &[
				"Target/Knowledge.redb#Contract.Condition",
				"Target/Knowledge.redb#Knowledge.Mined",
				"Target/Knowledge.redb#Projection.Consumer",
				"Target/Knowledge.redb#Contract.Schema",
				"Target/Knowledge.redb#Contract.Service",
				"Target/Knowledge.redb#Interface.Boundary",
				"Target/Knowledge.redb#Contract.Channel",
				"Target/Knowledge.redb#Contract.Proxy",
				"Target/Knowledge.redb#Interface.ExtensionPoint",
				"Target/Knowledge.redb#Lifecycle.StateFamily",
				"Target/Knowledge.redb#Inventory.Menu",
				"Target/Knowledge.redb#Interface.Host",
				"Target/Knowledge.redb#Interface.Host.Declaration.Entry",
				"Target/Knowledge.redb#Contract.Capability",
				"Target/Knowledge.redb#Interface.Extension",
				"Target/Knowledge.redb#Inventory.Keybinding",
				"Target/Knowledge.redb#Projection.Requirement",
				"Target/Knowledge.redb#Flow.Hook",
				"Target/Knowledge.redb#Contract.Composition",
				"Target/Knowledge.redb#Contract.Selection",
				"Target/Knowledge.redb#Flow.Rail",
				"Target/Knowledge.redb#Projection.Subscription",
				"Target/Knowledge.redb#Flow.Connection",
				"Target/Knowledge.redb#Build.Freeze",
				"Target/Knowledge.redb#Build.Lock",
				"Target/Knowledge.redb#Projection.View",
				"Target/Knowledge.redb#Knowledge.Concept",
				"Target/Knowledge.redb#Projection.Column",
				"Target/Knowledge.redb#Projection.Filter",
				"Target/Knowledge.redb#Projection.Listener",
				"Target/Knowledge.redb#Projection.Index",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/Conditions.rs",
				"Element/Mountain/Configuration/Generated/Rest/Mined.rs",
				"Element/Mountain/Configuration/Generated/Rest/Consumers.rs",
				"Element/Mountain/Configuration/Generated/Rest/Schemas.rs",
				"Element/Mountain/Configuration/Generated/Rest/Services.rs",
				"Element/Mountain/Configuration/Generated/Rest/Boundaries.rs",
				"Element/Mountain/Configuration/Generated/Rest/Channels.rs",
				"Element/Mountain/Configuration/Generated/Rest/Proxies.rs",
				"Element/Mountain/Configuration/Generated/Rest/ExtensionPoints.rs",
				"Element/Mountain/Configuration/Generated/Rest/StateFamilies.rs",
				"Element/Mountain/Configuration/Generated/Rest/Menus.rs",
				"Element/Mountain/Configuration/Generated/Rest/Hosts.rs",
				"Element/Mountain/Configuration/Generated/Rest/HostEntries.rs",
				"Element/Mountain/Configuration/Generated/Rest/Capabilities.rs",
				"Element/Mountain/Configuration/Generated/Rest/Extensions.rs",
				"Element/Mountain/Configuration/Generated/Rest/Keybindings.rs",
				"Element/Mountain/Configuration/Generated/Rest/Requirement.rs",
				"Element/Mountain/Configuration/Generated/Rest/Hooks.rs",
				"Element/Mountain/Configuration/Generated/Rest/Compositions.rs",
				"Element/Mountain/Configuration/Generated/Rest/Selections.rs",
				"Element/Mountain/Configuration/Generated/Rest/Rails.rs",
				"Element/Mountain/Configuration/Generated/Rest/Subscriptions.rs",
				"Element/Mountain/Configuration/Generated/Rest/Connections.rs",
				"Element/Mountain/Configuration/Generated/Rest/Freezes.rs",
				"Element/Mountain/Configuration/Generated/Rest/Locks.rs",
				"Element/Mountain/Configuration/Generated/Rest/Views.rs",
				"Element/Mountain/Configuration/Generated/Rest/Concepts.rs",
				"Element/Mountain/Configuration/Generated/Rest/Columns.rs",
				"Element/Mountain/Configuration/Generated/Rest/Filters.rs",
				"Element/Mountain/Configuration/Generated/Rest/Listeners.rs",
				"Element/Mountain/Configuration/Generated/Rest/Indexes.rs",
				"Element/Mountain/Configuration/Generated/Rest/Settlement.rs",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "",

			Renderers: &[],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Build.Mountain.Commands",

			Owner: "Maintain",

			Producer: "Model from Knowledge.redb",

			Source: "Element/Mountain/Composition/Configuration/Source/Fact/Commands/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Commands/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &["Target/Knowledge.redb#Contract.Command"],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/Commands.rs",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "",

			Renderers: &[],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Build.Mountain.Tauri",

			Owner: "Maintain",

			Producer: "Mountain Build",

			Source: "Element/Mountain/Composition/Configuration/Source/Tauri/Configure_Tauri.rs",

			Version: "1.0.0",

			Schema: "Land.Mountain.Tauri/1",

			Certificate: "",

			Regen: "cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy: "BuildOnly",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",


			Inputs: &[
				"Element/Mountain/tauri.conf.json",
				"Element/Mountain/Cargo.toml",
				"Element/Mountain/Proto/Vine.proto",
				"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon",
				"Substrate/Store/Source/Interface/Host/Declaration/Entry.rs",
				"Element/Sky/Target",
				"Element/Rest/Target/Microsoft/VSCode/out/vs",
				"Element/Rest/Target/Microsoft/VSCode/extensions",
				"Element/Rest/Target/Microsoft/VSCode/extensions.manifest.json",
				"Element/Rest/Target/Microsoft/VSCode/node_modules.asar",
				"Element/Rest/Target/Microsoft/VSCode/product.json",
				"Element/Rest/Target/Microsoft/VSCode/node_modules",
				"Element/Worker/Target/Worker.js",
				"Element/Worker/Target/Worker",
				"Element/Worker/Target/Telemetry",
			],

			Outputs: &["Element/Sky/Target/Static/Application"],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "",

			Renderers: &[],

			Mechanism: Mechanism::Config,

			Language: Language::Other,
		},
		Generator {
			ID: "Maintain.Codegen.DTO",

			Owner: "Maintain",

			Producer: "Maintain Codegen DTO",

			Source: "Element/Maintain/CodegenDTO/Source/Generator/DTO/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.DTO/1",

			Certificate: "Element/Sky/Source/Generated/DTO/Certificate.json",

			Regen: "cargo run -q -p Maintain -- Codegen DTO",

			Policy: "Mixed",

			Certificate_Policy: "Canonical",

			Status: "Migrated",


			Inputs: &[
				"Element/Maintain/DeriveDTO/Source/DTO/Manifest.rs",
				"Element/Maintain/DeriveDTO/Source/DTO/Manifest",
				"Element/Common/Configuration/Source/Contract/Authentication/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Chat/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Comments/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Configuration/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Debug/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Decoration/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Diagnostic/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Document/DTO.rs",
				"Element/Common/Configuration/Source/Runtime/DTO.rs",
				"Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/DTO.rs",
				"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO.rs",
				"Element/Common/Configuration/Source/Workbench/LanguageModel/DTO.rs",
				"Element/Common/Configuration/Source/Workbench/Localization/DTO.rs",
				"Element/Common/Configuration/Source/Workbench/Notebook/DTO.rs",
				"Element/Common/Configuration/Source/Workbench/Progress/DTO.rs",
				"Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO.rs",
				"Element/Common/Configuration/Source/Services/Surface/StatusBar/DTO.rs",
				"Element/Common/Configuration/Source/Services/Project/Storage/DTO.rs",
				"Element/Common/Configuration/Source/Services/Project/Tasks/DTO.rs",
				"Element/Common/Configuration/Source/Services/Quality/Testing/DTO.rs",
				"Element/Common/Configuration/Source/Services/Surface/TreeView/DTO.rs",
				"Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO.rs",
				"Element/Common/Configuration/Source/Services/Surface/Webview/DTO.rs",
				"Element/Common/Configuration/Source/Services/Surface/Window/DTO.rs",
				"Element/Common/Configuration/Source/Services/Project/Workspace/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Authentication/DTO",
				"Element/Common/Configuration/Source/Contract/Chat/DTO",
				"Element/Common/Configuration/Source/Contract/Comments/DTO",
				"Element/Common/Configuration/Source/Contract/Configuration/DTO",
				"Element/Common/Configuration/Source/Contract/Debug/DTO",
				"Element/Common/Configuration/Source/Contract/Diagnostic/DTO",
				"Element/Common/Configuration/Source/Contract/Document/DTO",
				"Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO",
				"Element/Common/Configuration/Source/Workbench/IPC/DTO",
				"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO",
				"Element/Common/Configuration/Source/Workbench/LanguageModel/DTO",
				"Element/Common/Configuration/Source/Workbench/Localization/DTO",
				"Element/Common/Configuration/Source/Workbench/Notebook/DTO",
				"Element/Common/Configuration/Source/Workbench/Progress/DTO",
				"Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO",
				"Element/Common/Configuration/Source/Services/Project/Storage/DTO",
				"Element/Common/Configuration/Source/Services/Project/Tasks/DTO",
				"Element/Common/Configuration/Source/Services/Quality/Testing/DTO",
				"Element/Common/Configuration/Source/Services/Surface/TreeView/DTO",
				"Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO",
				"Element/Common/Configuration/Source/Services/Surface/Window/DTO",
				"Element/Common/Configuration/Source/Services/Project/Workspace/DTO",
				"Element/Common/Configuration/Source/Runtime/Environment/Values/DTO/TelemetryConfiguration.rs",
				"Element/Maintain/CodegenContract/Source/Contract.rs",
				"Element/Maintain/CodegenContract/Source/Contract",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/platform/accessibility/common/accessibility.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/shared/tasks.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/contrib/testing/common/testTypes.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/common/views.ts",
				"Element/Common/Configuration/Source/Services/Project/Storage/DTO/StorageEntry.rs",
				"Element/Common/Configuration/Source/Services/Project/Storage/DTO/StorageChangeEvent.rs",
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Dispatch/Sky/Fn.rs",
			],

			Outputs: &[
				"Element/Sky/Source/Generated/DTO",
				"Element/Mountain/Configuration/Generated/DTO",
				"Element/Sky/Source/Generated/DTO/Certificate.json",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Shared.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/CodecRuntime.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/StatusBar.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/SourceControl.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Storage.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Terminal.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Task.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Debug.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Notebook.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Comments.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Webview.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Authentication.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Telemetry.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/TreeView.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Output.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Configuration.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Workspace.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Chat.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Testing.ts",
				"Element/Common/Configuration/Source/Generated/Contract/CrossLanguage.rs",
				"Element/Common/Configuration/Source/Generated/Contract.rs",
				"Target/Knowledge.redb#DerivedCrossLanguage",
			],

			Renderer: "tsrs",


			Gate: "CodegenCheck",

			Verb: "DTO",

			Renderers: &[
				"Element/Maintain/CodegenDTO/Source/Generator/DTO/Fn.rs",
				"Element/Maintain/CodegenDTO/Source/Generator/DTO/RenderRust.rs",
				"Element/Maintain/CodegenDTO/Source/Generator/DTO/RenderTs.rs",
				"Element/Maintain/CodegenDTO/Source/Generator/DTO/Alias/Tokens.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Codegen.MainThreadProtocol",

			Owner: "Maintain",

			Producer: "Maintain Codegen MainThreadProtocol",

			Source: "Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.MainThreadProtocolTable/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen MainThreadProtocol",

			Policy: "Mixed",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Target/Knowledge.redb#Upstream.VSCodeProtocol",
				"Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/Policy.rs",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/browser/mainThread*.ts",
			],

			Outputs: &[
				"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
				"Target/Knowledge.redb#DerivedMainThreadProtocol",
			],

			Renderer: "tsrs",


			Gate: "CodegenCheck",

			Verb: "MainThreadProtocol",

			Renderers: &[
				"Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/Fn.rs",
				"Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/Render/TypeScript.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},
		Generator {
			ID: "Maintain.Codegen.Protocol",

			Owner: "Maintain",

			Producer: "Maintain Codegen Protocol",

			Source: "Element/Maintain/CodegenProtocol/Source/Protocol/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Protocol/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Protocol",

			Policy: "Mixed",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Target/Knowledge.redb#Upstream.VSCodeProtocol",
				"Element/Maintain/CodegenProtocol/Source/Protocol/Policy.rs",
				"Element/Maintain/CodegenProtocol/Source/Protocol/Rpc.md",
				"Element/Maintain/CodegenProtocol/Source/Protocol/Vine.md",
				"Element/Maintain/CodegenProtocol/Source/Protocol/VineModule.md",
				"Element/Maintain/CodegenProtocol/Source/Protocol/VineProto.md",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Surface/RPC.rs",
				"Element/Vine/Configuration/Generated/RPC.rs",
				"Element/Vine/Configuration/Generated/Module.rs",
				"Element/Vine/Configuration/Generated/Protocol.proto",
				"Target/Knowledge.redb#DerivedProtocol",
			],

			Renderer: "Quote",


			Gate: "CodegenCheck",

			Verb: "Protocol",

			Renderers: &[
				"Element/Maintain/CodegenProtocol/Source/Protocol/Fn.rs",
				"Element/Maintain/CodegenProtocol/Source/Protocol/Render.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Codegen.LanguageFeatureSurface",

			Owner: "Maintain",

			Producer: "Maintain Codegen LanguageFeatureSurface",

			Source: "Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Fn.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.LanguageFeatureSurface/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen LanguageFeatureSurface",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Target/Knowledge.redb#Upstream.VSCodeSchema",
				"Target/Knowledge.redb#Upstream.VSCodeProtocol",
				"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/ProviderType.rs",
				"Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Policy.rs",
				"Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/LanguageFeatureSurface.md",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Surface/ILanguageFeaturesService.rs",
			],

			Renderer: "Quote",


			Gate: "CodegenCheck",

			Verb: "LanguageFeatureSurface",

			Renderers: &[
				"Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Fn.rs",
				"Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Render.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Codegen.Endpoint",

			Owner: "Maintain",

			Producer: "Maintain Codegen Endpoint",

			Source: "Element/Maintain/CodegenEndpoint/Source/Endpoint.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Endpoint/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Endpoint",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Element/Common/Configuration/Source/Endpoint/Table.rs",
				"Element/Common/Configuration/Source/Endpoint/Row.rs",
				"Element/Common/Configuration/Source/Endpoint/Validate.rs",
			],

			Outputs: &[
				"Element/Common/Configuration/Source/Generated/Endpoint.rs",
				"Element/Common/TypeScript/Generated/Endpoint.ts",
				"Element/Common/TypeScript/Generated/Endpoint/Constants.ts",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "Endpoint",

			Renderers: &[],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Codegen.SkyBridgeAdapters",

			Owner: "Maintain",

			Producer: "Maintain Codegen SkyBridgeAdapters",

			Source: "Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",

			Version: "1.0.0",

			Schema: "Land.SkyBridgeAdapters/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen SkyBridgeAdapters",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Target/Knowledge.redb#Upstream.VSCodeProtocol",
				"Target/Knowledge.redb#DerivedMainThreadProtocol",
				"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
				"Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json",
			],

			Outputs: &[
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Shared.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/MethodRows.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Diagnostics.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/SCM.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/LanguageFeatures.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Commands.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Dialogs.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Messages.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Decorations.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/EditorAndOutput.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/EditorOperations.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Debug.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Testing.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Task.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Terminal.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/WebView.ts",
			],

			Renderer: "tsrs",


			Gate: "CodegenCheck",

			Verb: "SkyBridgeAdapters",

			Renderers: &[],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},
		Generator {
			ID: "Maintain.Codegen.DiagnosticRegistry",

			Owner: "Maintain",

			Producer: "Maintain Codegen DiagnosticRegistry",

			Source: "Element/Maintain/CodegenDiagnosticRegistry/Source/DiagnosticRegistry.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.DiagnosticRegistry/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen DiagnosticRegistry",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Substrate/Hosted/Source/Diagnostic/CodeRegistry.rs",
				"Substrate/Hosted/Source/Diagnostic/MessageCatalog.rs",
				"Substrate/Hosted/Source/ErrorTaxonomy.rs",
			],

			Outputs: &[
				"Element/Common/TypeScript/Function/DiagnosticRegistry.ts",
				"Element/Common/TypeScript/Function/DiagnosticRegistry/Constants.ts",
			],

			Renderer: "tsrs",


			Gate: "CodegenCheck",

			Verb: "DiagnosticRegistry",

			Renderers: &[
				"Element/Maintain/CodegenDiagnosticRegistry/Source/DiagnosticRegistry.rs",
				"Substrate/Hosted/Source/Diagnostic/CodeRegistry.rs",
				"Substrate/Hosted/Source/Diagnostic/MessageCatalog.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},
		Generator {
			ID: "Maintain.Codegen.EnvironmentRegistry",

			Owner: "Maintain",

			Producer: "Maintain Codegen EnvironmentRegistry",

			Source: "Element/Maintain/CodegenEnvironmentRegistry/Source/EnvironmentRegistry.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.EnvironmentRegistry/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen EnvironmentRegistry",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Substrate/Hosted/Source/Environment/Registry.rs",
				"Substrate/Hosted/Source/Environment/Render.rs",
			],

			Outputs: &[
				"Substrate/Hosted/Source/Environment/Typed.rs",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Reader.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Hosted.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Store.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Console.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/OTel.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Mist.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Cache.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Mountain.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Maintain.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Grove.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/OS.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Air.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Node.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Test.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Cocoon.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Wind.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Rest.ts",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "EnvironmentRegistry",

			Renderers: &[
				"Element/Maintain/CodegenEnvironmentRegistry/Source/EnvironmentRegistry.rs",
				"Substrate/Hosted/Source/Environment/Render.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Codegen.URISchemeRegistry",

			Owner: "Maintain",

			Producer: "Maintain Codegen URISchemeRegistry",

			Source: "Element/Maintain/CodegenURISchemeRegistry/Source/URISchemeRegistry.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.URISchemeRegistry/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen URISchemeRegistry",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Element/Common/Configuration/Source/URI/Scheme/Table.rs",
				"Element/Common/Configuration/Source/URI/Scheme/Row.rs",
				"Element/Common/Configuration/Source/URI/Scheme/Validate.rs",
			],

			Outputs: &[
				"Element/Common/Configuration/Source/Generated/URISchemeRegistry.rs",
				"Element/Common/TypeScript/Generated/URISchemeRegistry.ts",
				"Element/Common/TypeScript/Generated/URISchemeRegistry/Constants.ts",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "URISchemeRegistry",

			Renderers: &[],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Codegen.TerminalRegistry",

			Owner: "Maintain",

			Producer: "Maintain Codegen TerminalRegistry",

			Source: "Element/Maintain/CodegenTerminalRegistry/Source/TerminalRegistry.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.TerminalRegistry/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen TerminalRegistry",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Element/Common/Configuration/Source/Terminal/Table/Shell/Rows.rs",
				"Element/Common/Configuration/Source/Terminal/Table/Profile/Rows.rs",
				"Element/Common/Configuration/Source/Terminal/Table/DefaultStep/Rows.rs",
				"Element/Common/Configuration/Source/Terminal/Table/Environment/Rows.rs",
				"Element/Common/Configuration/Source/Terminal/Table/OSC/Rows.rs",
				"Element/Common/Configuration/Source/Terminal/Table/PTY/Rows.rs",
				"Element/Common/Configuration/Source/Terminal/Table/Persistence/Rows.rs",
				"Element/Common/Configuration/Source/Terminal/Shell.rs",
				"Element/Common/Configuration/Source/Terminal/Profile.rs",
				"Element/Common/Configuration/Source/Terminal/DefaultStep.rs",
				"Element/Common/Configuration/Source/Terminal/Environment.rs",
				"Element/Common/Configuration/Source/Terminal/OSC.rs",
				"Element/Common/Configuration/Source/Terminal/PTY.rs",
				"Element/Common/Configuration/Source/Terminal/Persistence.rs",
				"Element/Common/Configuration/Source/Terminal/Validate.rs",
			],

			Outputs: &[
				"Element/Common/Configuration/Source/Generated/TerminalRegistry.rs",
				"Element/Common/TypeScript/Generated/TerminalRegistry.ts",
				"Element/Common/TypeScript/Generated/TerminalRegistry/Constants.ts",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "TerminalRegistry",

			Renderers: &[],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Codegen.ValueConverters",

			Owner: "Maintain",

			Producer: "Maintain Codegen ValueConverters",

			Source: "Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.ValueConverters/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen ValueConverters",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Element/Common/Configuration/Source/Value/Converter/Table.rs",
				"Element/Common/Configuration/Source/Value/Converter/Field.rs",
				"Element/Common/Configuration/Source/Value/Converter/Row.rs",
				"Element/Common/Configuration/Source/Value/Converter/Transform.rs",
				"Element/Common/Configuration/Source/Value/Converter/Kind.rs",
				"Element/Common/Configuration/Source/Value/Converter/Validate.rs",
				"Element/Maintain/DeriveDTO/Source/DTO/Manifest/Family.rs",
				"Element/Maintain/DeriveDTO/Source/DTO/Manifest",
				"Element/Common/Configuration/Source/Contract/Authentication/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Chat/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Comments/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Configuration/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Debug/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Decoration/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Diagnostic/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Document/DTO.rs",
				"Element/Common/Configuration/Source/Runtime/DTO.rs",
				"Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/DTO.rs",
				"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO.rs",
				"Element/Common/Configuration/Source/Workbench/LanguageModel/DTO.rs",
				"Element/Common/Configuration/Source/Workbench/Localization/DTO.rs",
				"Element/Common/Configuration/Source/Workbench/Notebook/DTO.rs",
				"Element/Common/Configuration/Source/Workbench/Progress/DTO.rs",
				"Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO.rs",
				"Element/Common/Configuration/Source/Services/Surface/StatusBar/DTO.rs",
				"Element/Common/Configuration/Source/Services/Project/Storage/DTO.rs",
				"Element/Common/Configuration/Source/Services/Project/Tasks/DTO.rs",
				"Element/Common/Configuration/Source/Services/Quality/Testing/DTO.rs",
				"Element/Common/Configuration/Source/Services/Surface/TreeView/DTO.rs",
				"Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO.rs",
				"Element/Common/Configuration/Source/Services/Surface/Webview/DTO.rs",
				"Element/Common/Configuration/Source/Services/Surface/Window/DTO.rs",
				"Element/Common/Configuration/Source/Services/Project/Workspace/DTO.rs",
				"Element/Common/Configuration/Source/Contract/Authentication/DTO",
				"Element/Common/Configuration/Source/Contract/Chat/DTO",
				"Element/Common/Configuration/Source/Contract/Comments/DTO",
				"Element/Common/Configuration/Source/Contract/Configuration/DTO",
				"Element/Common/Configuration/Source/Contract/Debug/DTO",
				"Element/Common/Configuration/Source/Contract/Diagnostic/DTO",
				"Element/Common/Configuration/Source/Contract/Document/DTO",
				"Element/Common/Configuration/Source/Workbench/FileSystem/Contract/DTO",
				"Element/Common/Configuration/Source/Workbench/IPC/DTO",
				"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO",
				"Element/Common/Configuration/Source/Workbench/LanguageModel/DTO",
				"Element/Common/Configuration/Source/Workbench/Localization/DTO",
				"Element/Common/Configuration/Source/Workbench/Notebook/DTO",
				"Element/Common/Configuration/Source/Workbench/Progress/DTO",
				"Element/Common/Configuration/Source/Services/Project/SourceControlManagement/DTO",
				"Element/Common/Configuration/Source/Services/Project/Storage/DTO",
				"Element/Common/Configuration/Source/Services/Project/Tasks/DTO",
				"Element/Common/Configuration/Source/Services/Quality/Testing/DTO",
				"Element/Common/Configuration/Source/Services/Surface/TreeView/DTO",
				"Element/Common/Configuration/Source/Services/Surface/UserInterface/DTO",
				"Element/Common/Configuration/Source/Services/Surface/Window/DTO",
				"Element/Common/Configuration/Source/Services/Project/Workspace/DTO",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/position.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/range.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/selection.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/location.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/textEdit.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/diagnostic.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/markdownString.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/notebooks.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/contrib/debug/common/debugProtocol.d.ts",
			],

			Outputs: &[
				"Element/Common/Configuration/Source/Generated/ValueConverters.rs",
				"Element/Common/TypeScript/Generated/ValueConverters.ts",
				"Element/Common/TypeScript/Generated/ValueConverters",
				"Element/Common/TypeScript/Generated/ValueConverters/Shared.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/Position.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/Range.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/Selection.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/Location.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/TextEdit.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/Diagnostic.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/MarkdownString.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/NotebookRange.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/DebugThread.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/DebugStackFrame.ts",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "ValueConverters",

			Renderers: &[],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Codegen.ObjectOwnership",

			Owner: "Maintain",

			Producer: "Maintain Codegen ObjectOwnership",

			Source: "Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.ObjectOwnership/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen ObjectOwnership",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Element/Common/Configuration/Source/ObjectOwnership/Table.rs",
				"Element/Common/Configuration/Source/ObjectOwnership/Row.rs",
				"Element/Common/Configuration/Source/ObjectOwnership/Validate.rs",
				"Element/Common/Configuration/Source/ObjectOwnership/Render.rs",
				"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Markers.rs",
				"Element/Mountain/Configuration/Source/Environment/Interface/StatusBarProvider/EntryManagement/SetStatusBarEntryImpl.rs",
				"Element/Sky/Source/Function/Sky/Bridge/InstallStatusbar.ts",
				"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
				"Element/Mountain/Test/App/FunctionalSmoke/Scenario/SCM/ProviderUniqueness.mjs",
				"Element/Mountain/Configuration/Generated/Rest/Commands.rs",
				"Element/Mountain/Configuration/Generated/ContributionRegistry.rs",
				"Element/Mountain/Configuration/Source/Command/Registry.rs",
				"Element/Mountain/Configuration/Source/Command/Bootstrap/Registration/RegisterNativeCommands.rs",
				"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Webviews/WebviewState.rs",
				"Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Contract/ImplWebviewProvider.rs",
				"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Terminals.rs",
				"Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Contract/ImplTerminalProvider.rs",
				"Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider/Contract/ImplTesting.rs",
				"Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider.rs",
				"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Testing/TestingState.rs",
				"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Features/ServiceState.rs",
				"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugState.rs",
				"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugState/RegisterDebugConfigurationProvider.rs",
				"Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration.rs",
				"Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration/RegisterProvider.rs",
				"Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/Registration/RegisterProvider.rs",
			],

			Outputs: &[
				"Element/Common/Configuration/Source/Generated/ObjectOwnership.rs",
				"Element/Common/TypeScript/Generated/ObjectOwnership.ts",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "ObjectOwnership",

			Renderers: &[
				"Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership.rs",
				"Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership/Families.rs",
				"Element/Common/Configuration/Source/ObjectOwnership/Render.rs",
			],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Codegen.PathLayout",

			Owner: "Maintain",

			Producer: "Maintain Codegen PathLayout",

			Source: "Element/Maintain/CodegenPathLayout/Source/PathLayout.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.PathLayout/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen PathLayout",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Element/Common/Configuration/Source/Domain/Profile/Layout",
			],

			Outputs: &["Element/Common/TypeScript/Generated/PathLayout.ts"],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "PathLayout",

			Renderers: &[],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},
		Generator {
			ID: "Maintain.Codegen.EnvironmentDescriptor",

			Owner: "Maintain",

			Producer: "Maintain Codegen EnvironmentDescriptor",

			Source: "Element/Maintain/CodegenEnvironmentDescriptor/Source/EnvironmentDescriptor.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.EnvironmentDescriptor/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen EnvironmentDescriptor",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Element/Common/Configuration/Source/Domain/EnvironmentDescriptor/Schema.rs",
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/EnvironmentDescriptor/Resolve.rs",
				"Element/Common/Configuration/Source/Domain/EnvironmentDescriptor/Project.rs",
				"Element/Common/Configuration/Source/Domain/Profile/Layout/Storage/DefaultProfileID.rs",
				"Element/Common/Configuration/Source/Domain/Profile/Layout/Storage/DefaultProfileName.rs",
				"Element/Common/Configuration/Source/Domain/Profile/Layout/Storage/UserDir.rs",
				"Element/Common/Configuration/Source/Domain/Profile/Layout/Storage/ProfilesDir.rs",
				"Element/Common/Configuration/Source/Domain/Profile/Layout/Table/Resources.rs",
				"Element/Common/Configuration/Source/Domain/Profile/Layout/Resolve.rs",
				"Element/Common/Configuration/Source/Domain/Profile/Layout/Row.rs",
			],

			Outputs: &[
				"Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "EnvironmentDescriptor",

			Renderers: &[
				"Element/Maintain/CodegenEnvironmentDescriptor/Source/EnvironmentDescriptor.rs",
				"Element/Common/Configuration/Source/Domain/EnvironmentDescriptor/Project.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},
		Generator {
			ID: "Maintain.Codegen.Route",

			Owner: "Maintain",

			Producer: "Maintain Codegen Route",

			Source: "Element/Maintain/CodegenRoute/Source/Route.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Route/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Route",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &[
				"Element/Common/Configuration/Source/Domain/Route",
				"Element/Common/Configuration/Source/Domain/RouteShell",
			],

			Outputs: &[
				"Element/Cocoon/Source/Configuration/Route/Value/RoutePolicies.ts",
				"Element/Cocoon/Source/Configuration/Route/Value/ProfilePresets.ts",
				"Element/Cocoon/Source/Configuration/Route/Value/Overlays.ts",
				"Element/Cocoon/Source/Configuration/Route/Value/MountainPresets.ts",
				"Element/Sky/Source/Shell/RouteShell/Value/ShellTable.ts",
				"Element/Sky/Source/Shell/RouteShell/Value/Variants.ts",
				"Element/Sky/Source/Shell/RouteShell/Type/PackName.ts",
				"Element/Sky/Source/Shell/RouteShell/Value/BundledPages.ts",
				"Element/Wind/Source/Configuration/Route/Dimension/CompileValue.ts",
				"Element/Wind/Source/Configuration/Route/Dimension/ExtensionHostValue.ts",
				"Element/Wind/Source/Configuration/Route/Dimension/ShellValue.ts",
				"Element/Wind/Source/Configuration/Route/Dimension/TransportValue.ts",
				"Element/Wind/Source/Configuration/Route/Dimension/WorkbenchValue.ts",
				"Element/Wind/Source/Configuration/Route/Value/Overlays.ts",
				"Element/Wind/Source/Configuration/Route/Value/ProfileRoutes.ts",
				"Element/Wind/Source/Configuration/Route/Value/Profiles.ts",
				"Element/Wind/Source/Configuration/Route/Value/RoutePresets.ts",
				"Element/Wind/Source/Configuration/Route/Value/ShellVariants.ts",
				"Element/Wind/Source/Configuration/RouteCatalog/Value/RouteCatalog.ts",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "Route",

			Renderers: &[
				"Element/Maintain/CodegenRoute/Source/Route.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/CocoonOverlays.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/Dimension_TypeScript.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/MountainPresets.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/Overlays.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/ProfilePresets.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/ProfileRoutes.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/Profiles.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/RouteCatalog.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/RoutePolicies.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/RoutePresets.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/Support/Policy/Policy_Binding.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/Support/Policy/Policy_Bindings.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/Support/Policy/Policy_Key.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/Support/Policy/Policy_Rules_Block.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/Support/Text/Axes_Literal.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/Support/Text/Compile_Array.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/Support/Text/Context_Slot.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/Support/Text/Header.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/Support/Text/Key.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/Support/Text/Kind_Block.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/Support/Text/Origin_Line.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project/Support/Text/Quote.rs",
				"Element/Common/Configuration/Source/Domain/RouteShell/Project.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},
		Generator {
			ID: "Maintain.Codegen.WindBridge",

			Owner: "Maintain",

			Producer: "Maintain Codegen WindBridge",

			Source: "Element/Maintain/CodegenWindBridge/Source/WindBridge.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.WindBridge/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen WindBridge",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",


			Inputs: &["Element/Common/Configuration/Source/Domain/WindBridge"],

			Outputs: &[
				"Element/Wind/Source/Registry/Tiles/Generated/WindTiles.ts",
				"Element/Wind/Source/Shim/Generated/ServiceRedirects.ts",
			],

			Renderer: "Raw",


			Gate: "CodegenCheck",

			Verb: "WindBridge",

			Renderers: &[
				"Element/Maintain/CodegenWindBridge/Source/WindBridge.rs",
				"Element/Common/Configuration/Source/Domain/WindBridge/Tiles.rs",
				"Element/Common/Configuration/Source/Domain/WindBridge/Redirects.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},
		Generator {
			ID: "Maintain.ContributionGraph",

			Owner: "Maintain",

			Producer: "Maintain ContributionGraph",

			Source: "Element/Maintain/Configuration/Source/ContributionGraph/DCE.rs",

			Version: "1.0.0",

			Schema: "Land.ContributionGraph/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- ContributionGraph Emit",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Inputs: &[
				"Element/Maintain/Configuration/Source/ContributionGraph",
				"Element/Rest/Configuration/Generated/ContributionLiveness.rs",
			],

			Outputs: &["Element/Rest/Configuration/Generated/ContributionLiveness.rs"],

			Renderer: "Rust",

			Gate: "derivations",

			Verb: "",

			Renderers: &[
				"Element/Maintain/Configuration/Source/ContributionGraph/DCE.rs",
				"Element/Maintain/Configuration/Source/ContributionGraph/DCE/Render.rs",
			],

			Mechanism: Mechanism::Config,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.LeafPools",

			Owner: "Maintain",

			Producer: "Maintain LeafPools",

			Source: "Element/Maintain/Configuration/Source/CLI/Run/Generate/LeafPools/Render.rs",

			Version: "1.0.0",

			Schema: "Land.LeafPools/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- LeafPools",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Inputs: &[
				"Element/Maintain/Configuration/Source/Derivation/SourceInventory",
				"Element/Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService",
				"Element/Rest/Configuration/Source/Inline/Runtime",
			],

			Outputs: &[
				"Element/Rest/Configuration/Source/Substitute/Install/Provider/Gallery_Leaves.rs",
				"Element/Rest/Configuration/Source/Inline/Runtime/Contract/Names.rs",
				"Element/Rest/Configuration/Source/Inline/Runtime/Contract/Sources.rs",
			],

			Renderer: "Rust",

			Gate: "derivations",

			Verb: "",

			Renderers: &[],

			Mechanism: Mechanism::Quote,

			Language: Language::Rust,
		},
		Generator {
			ID: "Maintain.Codegen.TypeScriptMirror",

			Owner: "Maintain",

			Producer: "Maintain Codegen TypeScriptMirror",

			Source: "Element/Maintain/CodegenTypeScriptMirror/Source/TypeScriptMirror.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.TypeScriptMirror/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen TypeScriptMirror",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Inputs: &[
				"Substrate/Carrier/Source/Library.rs",
				"Substrate/Carrier/Source/ClosedFamilyModel.rs",
				"Substrate/Carrier/Source/ContainerSchema.rs",
				"Substrate/Carrier/Source/CarrierModel.rs",
				"Substrate/Carrier/Source/RelationModel.rs",
				"Substrate/Carrier/Source/PlaceholderModel.rs",
				"Substrate/Carrier/Source/MeasureModel.rs",
				"Substrate/Carrier/Source/Ontology/Classification.rs",
				"Substrate/Carrier/Source/Ontology/Capabilities.rs",
				"Substrate/Carrier/Source/Ontology/Descriptor.rs",
				"Substrate/Carrier/Source/Ontology/Relations.rs",
				"Substrate/Carrier/Source/Mirror",
			],

			Outputs: &[
				"Element/Common/TypeScript/Interface/Container.ts",
				"Element/Common/TypeScript/Interface/Container/Atom.ts",
				"Element/Common/TypeScript/Interface/Container/Carrier.ts",
				"Element/Common/TypeScript/Interface/Container/Channel.ts",
				"Element/Common/TypeScript/Interface/Container/Container.ts",
				"Element/Common/TypeScript/Interface/Container/Entity.ts",
				"Element/Common/TypeScript/Interface/Container/Facet.ts",
				"Element/Common/TypeScript/Interface/Container/Graph.ts",
				"Element/Common/TypeScript/Interface/Container/Kind.ts",
				"Element/Common/TypeScript/Interface/Container/Link.ts",
				"Element/Common/TypeScript/Interface/Container/Measurement.ts",
				"Element/Common/TypeScript/Interface/Container/Placeholder.ts",
				"Element/Common/TypeScript/Interface/Ontology.ts",
				"Element/Common/TypeScript/Interface/Ontology/Capabilities.ts",
				"Element/Common/TypeScript/Interface/Ontology/Classification.ts",
				"Element/Common/TypeScript/Interface/Ontology/Descriptor.ts",
				"Element/Common/TypeScript/Interface/Ontology/Identity.ts",
				"Element/Common/TypeScript/Interface/Ontology/Instances.ts",
				"Element/Common/TypeScript/Interface/Ontology/Registry.ts",
				"Element/Common/TypeScript/Interface/Ontology/Relations.ts",
				"Element/Common/TypeScript/Interface/Ontology/UniversalType.ts",
				"Element/Common/TypeScript/Interface/Ontology/Validation.ts",
			],

			Renderer: "Syntactic",

			Gate: "CodegenCheck",

			Verb: "TypeScriptMirror",

			Renderers: &[
				"Element/Maintain/CodegenTypeScriptMirror/Source/TypeScriptMirror.rs",
				"Element/Maintain/CodegenTypeScriptMirror/Source/TypeScriptMirror/Render.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},
	];

	static RESOLVED: std::sync::OnceLock<Vec<Generator>> =
		std::sync::OnceLock::new();

	RESOLVED
		.get_or_init(|| {
			ROWS
				.iter()
				.map(|Row| {
					let mut Row = *Row;

					if Row.Renderers.is_empty() {
						Row.Renderers =
							crate::Generator::Source_Renderers::Fn(Row.Source);
					}

					Row
				})
				.collect()
		})
		.as_slice()
}

use crate::Generator::Struct as Generator;
use crate::Generator::Language::Enum as Language;
use crate::Generator::Mechanism::Enum as Mechanism;
