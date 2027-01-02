//! # GeneratorRegistry::Generator::Generators: committed generator rows
//!
//! ## Contract
//!
//! - `Fn`: committed generator rows.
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

			Model: "Product::Document at Element/Sky/Public/product.json plus the resolved Product* environment overlay",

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

			Effect: "Merge the resolved Product* variables into product.json when the bytes differ and render the Rest bundle manifest typed TypeScript projection from the Rest bundle owner schema",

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

			Version: "1.0.0",

			Schema: "Land.Codegen.Identity/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Identity",

			Policy: "Mixed",

			Certificate_Policy: "GateOnly",

			Status: "Legacy",

			Model: "CodegenIdentity::Identity::Struct projected from product.json plus the folded LanguageID/Vocabulary enums, derived-store identifier rows, the BuildInfo product/version/channel/commit projections and the extensionsGallery constants Common::Probe::Gallery reads",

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

			Effect: "Emit the typed identity module (Common TypeScript + Rust, including the product gallery constants), the BuildInfo Rust/TS/Docs/Tauri projections and the folded identifier-vocabulary Rust module, publish DerivedIdentifierVocabulary rows to Target/Knowledge.redb, fan product.json copies into the runtime targets and return whether any output changed",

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

			Model: "Common::IPC::{Channel,SkyEvent,Route} rows plus the Wind/Sky/Mountain handler and discard vocabularies",

			Inputs: &[
				"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Alias.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/StockChannel.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Tier.rs",
				"Target/Knowledge.redb#Contract.Channel",
				"Target/Knowledge.redb#Contract.Schema",
				"Target/Knowledge.redb#DerivedProtocol",
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Router.rs",
				"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericNotification/Dispatcher.rs",
				"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Secrets/CreateEffect.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Test/Support/Aliases.rs",
				"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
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
			],

			Renderer: "tsrs",

			Effect: "Render and write the eight IPC and registry artefacts (the channel mirror emits Channel.ts, Channel.Constants.ts and Channel.Table.ts) when their bytes differ",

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

			Model: "Derive::IPC::Project::Operation::Operation for the pinned diskFileSystemProviderClient.stat operation",

			Inputs: &[
				"Dependency/Microsoft/Dependency/Editor/src/vs/platform/files/common/diskFileSystemProviderClient.ts",
			],

			Outputs: &[
				"Target/Knowledge/Plan/IPC.redb",
				"Target/Knowledge/Plan/IPCStat.ts",
				"Element/Wind/Source/Service/Generated/IPCStat.ts",
			],

			Renderer: "tsrs",

			Effect: "Record the IPC operation plan and write its TypeScript projection and export receipt",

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

			Model: "CodegenTier::Output::Tier::Table::Capability rows (name, allowed values, default)",

			Inputs: &[
				"Element/Maintain/CodegenTier/Source/Tier.ts",
				"Element/Maintain/FeatureCore/Source/Registry.rs",
			],

			Outputs: &["Element/Wind/Source/Utility/Tier.ts"],

			Renderer: "tsrs",

			Effect: "Emit the Wind tier mirror from the capability table",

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

			Model: "Runtime::Walk::Skip::Build::Const, Dependency::Const, Generated::Const and Cache::Const",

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

			Effect: "Project the three per-owner directory fences from the one shared Runtime::Walk::Skip owner",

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

			Model: "DeriveReverse::Reverse::Project::Derived rows: the route rows plus the ExtHost protocol projection selected from the Rest Store::Contract::Proxy and Store::Contract::Schema rows",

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

			Effect: "Render the reverse route manifest, the typed reverse route adapters and the ExtHost protocol projection, and splice the generated RouteFacts section into the authored policy",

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

			Model: "typed CodegenServices::Services::Record::Manifest table plus Rest service and schema facts",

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
				"Element/Common/Configuration/Source/Generated/ServiceRegistry.rs",
			],

			Renderer: "tsrs",

			Effect: "Render the Sky bridge service-bag declarations, compact service keys/reader registry and lazy service row table from the manifest and facts",

			Gate: "CodegenCheck",

			Verb: "Services",

			Renderers: &[
				"Element/Maintain/CodegenServices/Source/Services/Run.rs",
				"Element/Maintain/CodegenServices/Source/Services/Render.rs",
				"Element/Maintain/CodegenServices/Source/Services/Registry/RenderRust.rs",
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

			Model: "Common::Transport::Manifest::Entry rows derived by DeriveTransport::Transport from the Rest facts, Common IPC/SkyEvent registries, the derived ExtHostRPC protocol rows (Target/Knowledge.redb#DerivedProtocol), the derived MainThreadProtocol rows (Target/Knowledge.redb#DerivedMainThreadProtocol), the Common Domain Route tables, Maintain ReverseRoutes, HandlerRegistry, EffectClaims and ChannelServer CHANNELS",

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
				"Element/Common/Configuration/Source/Domain/Route/Presets.rs",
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

			Effect: "Render the Rust transport manifest table and the canonical Rust and TypeScript SurfaceDescriptor projection (including SkyEvent, SwallowPolicy, Reverse and DisablePolicy policy rows) from the derived model when their bytes differ",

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

			Model: "Maintain::Functionality::Catalog projected into canonical FunctionalityRegistry Container rows, typed Rust/TypeScript projections and Store::Derived::FunctionalityRegistry publication",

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
				"Target/Knowledge.redb#DerivedFunctionalityRegistry",
			],

			Renderer: "quote!",

			Effect: "Emit the typed Rust and TypeScript FunctionalityRegistry projections and publish the canonical FunctionalityRegistry derived rows when their bytes differ",

			Gate: "FunctionalityRegistryCheck",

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

			Model: "Store::Upstream::VSCodeDTSSurface rows and typed Grove APIBridge policy rows projected into the Grove BuiltinMethods generated projection",

			Inputs: &[
				"Target/Knowledge.redb#Upstream.VSCodeDTSSurface",
				"Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge.rs",
				"Element/Maintain/Configuration/Source/Derivation/GroveAPIBridge/Policy.rs",
			],

			Outputs: &[
				"Element/Grove/Configuration/Generated/BuiltinMethods.rs",
			],

			Renderer: "Quote",

			Effect: "Emit the Grove built-in API method rows (upstream vscode.d.ts surface facts plus typed policy) as the generated BuiltinMethods projection when its bytes differ",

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

			Model: "Compositional::Environment::Prewarm rows for Hosted::Environment::Registry Scope::Baked build-only inputs over the resolved environment, resolved through Hosted::Environment::Baked::Snapshot",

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

			Effect: "Emit environment build directives and write the OUT_DIR environment snapshot table consumed through Hosted::Environment::Baked",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Config/Environment.rs",
			],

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

			Model: "Lower::Lowering::Entry::Plan::Fn over the Editor plan record in Knowledge.redb",

			Inputs: &[
				"Target/Knowledge.redb#Build.Plan.Editor",
				"Element/Mountain/Lower/Configuration/Source",
				"Element/Mountain/Composition/Configuration/Source/Model/Header/EditorModel.md",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/EditorModel.rs",
			],

			Renderer: "Raw",

			Effect: "Lower the Editor plan and write EditorModel.rs",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Model.rs",
			],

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

			Model: "Lower::Track model derived from the Mountain source tree",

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

			Effect: "Derive the track registration table and write TrackModel.rs",

			Gate: "TrackModelCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Model.rs",
			],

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

			Model: "Constructive::Emit::Emit_Cfg_Flags over the active rails in Knowledge.redb",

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

			Effect: "Fold the cfg and check-cfg directives into the build record",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Config/Cfg.rs",
			],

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

			Model: "Common::Agent::Directory::Row joined with Common::Agent::Directory policy",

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

			Effect: "Write the agent directory module",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Fact/Agent/Fn.rs",
			],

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

			Model: "Rest::Fact::Constants::Row projected to the selected Rust consts",

			Inputs: &["Target/Knowledge.redb#Upstream.Constant"],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/Constants.rs",
			],

			Renderer: "Raw",

			Effect: "Write the selected upstream constants",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Fact/Constants/Fn.rs",
			],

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

			Model: "Common::TauriConfig::Row projected to the selected Rust consts",

			Inputs: &["Target/Knowledge.redb#Upstream.TauriConfig"],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/TauriConfig.rs",
			],

			Renderer: "Raw",

			Effect: "Write the Tauri configuration constants",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Fact/TauriConfig/Fn.rs",
			],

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

			Model: "Common::LifecyclePhase::Row projected to u8 consts",

			Inputs: &["Target/Knowledge.redb#Upstream.LifecyclePhase"],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/Lifecycle.rs",
			],

			Renderer: "Raw",

			Effect: "Write the lifecycle phase constants",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Fact/Lifecycle/Fn.rs",
			],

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

			Model: "Constructive::Emit::Expanded_Registries (Terminal table)",

			Inputs: &[
				"Target/Knowledge.redb#Contract.Command",
				"Target/Knowledge.redb#Lifecycle.Terminal",
			],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/Terminals.rs",
			],

			Renderer: "Raw",

			Effect: "Write the expanded-only terminal registry table",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Registry.rs",
			],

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

			Model: "Constructive::Emit::Registries settled registry set",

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

			Effect: "Fold, expand and fold the registry set until it settles, then write the settled tables and receipt",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Registry.rs",
			],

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

			Model: "Rest::Fact::Commands::Row rows",

			Inputs: &["Target/Knowledge.redb#Contract.Command"],

			Outputs: &[
				"Element/Mountain/Configuration/Generated/Rest/Commands.rs",
			],

			Renderer: "Raw",

			Effect: "Write the command table",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Fact/Commands/Fn.rs",
			],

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

			Model: "The Sky static application tree materialized into the embedded frontend",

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

			Effect: "Materialize the static application tree for the embedded frontend without rewriting the tracked Tauri configuration",

			Gate: "MountainSourceGeneratedCheck",

			Verb: "",

			Renderers: &[
				"Element/Mountain/Composition/Configuration/Source/Tauri/Configure_Tauri.rs",
			],

			Mechanism: Mechanism::Config,

			Language: Language::Other,
		},
		Generator {
			ID: "Maintain.Derive.Implementation",

			Owner: "Maintain",

			Producer: "Maintain Implementation",

			Source: "Element/Maintain/Implementation/Source/Library.rs",

			Version: "1.0.0",

			Schema: "Land.ImplementationState/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Implementation",

			Policy: "BuildOnly",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Land.ImplementationState/1 static snapshot derived from Rest facts, the typed Derived::Surface/Protocol/MainThreadProtocol rows, the Common Domain Route tables, HandlerRegistry, EffectClaims, ReverseRoutes, TrackModel, Relay.ts, Channel/SkyEvent, SkyChannels and Rest surfaces/proxies",

			Inputs: &[
				"Target/Knowledge.redb#Contract.Channel",
				"Target/Knowledge.redb#Contract.Command",
				"Target/Knowledge.redb#Contract.Proxy",
				"Target/Knowledge.redb#Contract.Schema",
				"Target/Knowledge.redb#Contract.Service",
				"Target/Knowledge.redb#Inventory.Surface",
				"Target/Knowledge.redb#Lifecycle.Event",
				"Target/Knowledge.redb#DerivedSurface",
				"Target/Knowledge.redb#DerivedProtocol",
				"Target/Knowledge.redb#DerivedMainThreadProtocol",
				"Target/Knowledge.redb#Upstream.EffectClaim",
				"Target/Knowledge.redb#Upstream.EffectClaimSnapshot",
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
				"Element/Common/Configuration/Source/Domain/Route/Routes.rs",
				"Element/Common/Configuration/Source/Domain/Route/Presets.rs",
				"Element/Common/Configuration/Source/Domain/Route/Profiles.rs",
				"Element/Common/Configuration/Source/Domain/Route/Overlays.rs",
				"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
				"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts",
				"Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts",
				"Element/Cocoon/Source/Configuration/Route/Value/RoutePolicies.ts",
				"Element/Wind/Source/IPC/SkyEvent.ts",
				"Element/Wind/Source/IPC/Channel.ts",
				"Element/Vine/Configuration/Source/Route/Table/Routes.rs",
				"Element/Sky/Source/Function/Generated/SkyChannels.ts",
				"Element/Sky/Source",
				"Element/Maintain/CodegenSync/Source/Sync/SkyChannels.ts",
				"Element/Mountain/Configuration/Source",
				"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.rs",
				"Element/Mountain/Configuration/Source/IPC/ChannelServer/Registry/Channels.rs",
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers",
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch",
				"Element/Mountain/Configuration/Source/VSCodeAPI",
				"Element/Mountain/Configuration/Source/ExtHostRPC",
				"Element/Mountain/Configuration/Source/VSCode",
				"Element/Mountain/Configuration/Source/Tile/Registry/Tiles.rs",
				"Element/Mountain/Configuration/Source/Binary/IPC/Message/InvokeCommand.rs",
				"Element/Mountain/Configuration/Generated/Rest/TrackModel.rs",
				"Element/Mountain/Configuration/Generated/Transport/Manifest.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel",
				"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs",
				"Substrate/Store/Source/Foundation/Vocabulary.rs",
				"Element/Maintain/GeneratorRegistry/Source",
				"Element/Maintain/DeriveDTO/Source/DTO/Manifest",
				"Element/Vine/Configuration/Source",
			],

			Outputs: &["Target/Knowledge.redb#DerivedImplementationState"],

			Renderer: "JSON",

			Effect: "Publish the static implementation-state snapshot as typed Derived::ImplementationState rows in Target/Knowledge.redb",

			Gate: "ImplementationStateCheck",

			Verb: "",

			Renderers: &[
				"Element/Maintain/Implementation/Source/Library.rs",
				"Element/Maintain/Implementation/Source/Implementation/Derive/Fn.rs",
			],

			Mechanism: Mechanism::Macro,

			Language: Language::TypeScript,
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

			Model: "DeriveDTO::DTO::Project projected to Syntactic::TypeScript::Model::{Type_Decl,Import_Decl} and quote! aliases over the typed DeriveDTO::DTO::Manifest tables (Family, Mapped, Pending, Allow), folded with Contract::{Derive,Render} (typed schema in Contract/Facts.rs) for the cross-language contract codecs emitted as compact positional field rows over the shared CodecRuntime helpers",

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

			Effect: "Emit the Sky TypeScript DTO declarations and Mountain Rust DTO aliases plus the folded cross-language contract codecs (shared runtime module, compact codec runtime module, one module per contract family and the compatibility barrel) when their bytes differ, certify the combined domain in one DTO certificate, and publish typed CrossLanguage rows to Target/Knowledge.redb",

			Gate: "DTOParity",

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

			Model: "Rest protocol fact Target/Knowledge.redb#Upstream.VSCodeProtocol plus the typed CodegenMainThreadProtocol::MainThreadProtocol::Policy owner (wire overrides, legacy rows, reviewed shapes, ownership rules, payload mappings); emits every MainThread method row plus all 89 upstream MainThread* shape metadata rows (including the three method-less shapes) and the canonical MainContext digest",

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

			Effect: "Emit the Cocoon MainThread wire, ownership, parameter-shape, shape-metadata and digest table from Rest protocol facts and authored policy when bytes differ",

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

			Model: "Rest protocol fact Target/Knowledge.redb#Upstream.VSCodeProtocol plus the typed CodegenProtocol::Protocol::Policy owner (provider overrides, excluded shapes, default provider/match/state and tile prefix); emits the ExtHostRPC handler, method, dispatch and gap rows shared by Mountain Generated/Surface/RPC.rs, Vine RPC.rs/Module.rs/Protocol.proto and the typed Derived::Protocol rows",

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

			Effect: "Emit the Mountain and Vine RPC handler, method, dispatch and gap tables and the Vine proto from Rest protocol facts and the typed protocol policy when bytes differ, and publish the same rows as typed Derived::Protocol rows",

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

			Model: "Rest facts Target/Knowledge.redb#Upstream.VSCodeSchema and #Upstream.VSCodeProtocol, the Common ProviderType DTO enum and the typed CodegenLanguageFeatureSurface::LanguageFeatureSurface::Policy owner (variant -> schema field, provide method and prepare method tables); emits Mountain Generated/Surface/ILanguageFeaturesService.rs",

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

			Effect: "Emit Mountain's ProviderType language-feature surface map from the upstream schema and protocol facts and the typed policy when bytes differ",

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

			Model: "Common::Endpoint::Table::Rows validated by Common::Endpoint::Validate::Fn",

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

			Effect: "Emit the Rust and TypeScript fixed-endpoint constants from the Common endpoint table when their bytes differ",

			Gate: "CodegenCheck",

			Verb: "Endpoint",

			Renderers: &["Element/Maintain/CodegenEndpoint/Source/Endpoint.rs"],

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

			Model: "Rest vscode-protocol facts joined with typed Store::Derived MainThreadProtocol rows (Target/Knowledge.redb#DerivedMainThreadProtocol) and the authored SkyBridgeAdaptersPolicy manifest",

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

			Effect: "Render the typed Sky bridge adapter modules (shared runtime, method rows, one module per family and the compatibility barrel; registration tables, DTO decoders, handle map and owner/origin guards) from facts, protocol rows and policy when bytes differ",

			Gate: "CodegenCheck",

			Verb: "SkyBridgeAdapters",

			Renderers: &[
				"Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",
			],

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

			Model: "Hosted::Diagnostic::CodeRegistry authored rows rendered to TypeScript",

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

			Effect: "Emit the generated TypeScript diagnostic code registry and its compact constants module from the Hosted authored rows when bytes differ",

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

			Model: "Hosted::Environment::Registry::Rows projected through Hosted::Environment::Render to typed Rust and TypeScript accessors",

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

			Effect: "Emit the typed Rust and TypeScript environment accessor projections from the Hosted registry when their bytes differ",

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

			Model: "Common::URI::Scheme::Table::Rows validated by Common::URI::Scheme::Validate::Table",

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

			Effect: "Emit the Rust and TypeScript URI-scheme registry projections from the Common scheme table when their bytes differ",

			Gate: "CodegenCheck",

			Verb: "URISchemeRegistry",

			Renderers: &[
				"Element/Maintain/CodegenURISchemeRegistry/Source/URISchemeRegistry.rs",
			],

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

			Model: "Common::Terminal::Table rows validated by Common::Terminal::Validate::Table",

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

			Effect: "Emit the Rust and TypeScript terminal registry projections from the Common terminal table when their bytes differ",

			Gate: "CodegenCheck",

			Verb: "TerminalRegistry",

			Renderers: &[
				"Element/Maintain/CodegenTerminalRegistry/Source/TerminalRegistry.rs",
			],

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

			Model: "Common::Value::Converter::Table rows validated against the derived Common DTO project and the pinned upstream TypeScript declarations",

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

			Effect: "Emit the Rust wire converters and TypeScript upstream value converters from the Common value-type conversion table when their bytes differ",

			Gate: "CodegenCheck",

			Verb: "ValueConverters",

			Renderers: &[
				"Element/Maintain/CodegenValueConverters/Source/ValueConverters.rs",
			],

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

			Model: "Common::ObjectOwnership::Table::Rows validated by Common::ObjectOwnership::Validate::Table and rendered through Common::ObjectOwnership::Render",

			Inputs: &[
				"Element/Common/Configuration/Source/ObjectOwnership/Table.rs",
				"Element/Common/Configuration/Source/ObjectOwnership/Row.rs",
				"Element/Common/Configuration/Source/ObjectOwnership/Validate.rs",
				"Element/Common/Configuration/Source/ObjectOwnership/Render.rs",
				"Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Markers.rs",
				"Element/Mountain/Configuration/Source/Environment/Interface/StatusBarProvider/EntryManagement/SetStatusBarEntryImpl.rs",
				"Element/Sky/Source/Function/Sky/Bridge/InstallStatusbar.ts",
				"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
				"Element/Mountain/Test/App/FunctionalSmoke.mjs",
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

			Effect: "Emit the Rust and TypeScript per-object ownership projections from the Common object-ownership table when their bytes differ",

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

			Model: "Common::Profile::Layout::Table::Rows::All validated by Common::Profile::Layout::Validate::Fn and rendered through Common::Profile::Layout::Project::Fn",

			Inputs: &[
				"Element/Common/Configuration/Source/Domain/Profile/Layout",
			],

			Outputs: &["Element/Common/TypeScript/Generated/PathLayout.ts"],

			Renderer: "Raw",

			Effect: "Emit the TypeScript path-layout projection from the Common path-layout table when its bytes differ",

			Gate: "CodegenCheck",

			Verb: "PathLayout",

			Renderers: &[
				"Element/Maintain/CodegenPathLayout/Source/PathLayout.rs",
			],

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

			Model: "Common EnvironmentDescriptor::{Schema, Project} consumed through the declared Common dependency and rendered through Common Project::Fn over Common::Profile::Layout",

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

			Effect: "Emit the TypeScript environment-descriptor projection from the Common environment-descriptor schema and Common path layout when its bytes differ",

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

			Model: "Common::Domain::Route::{Routes,Profiles,Overlays,Dimension} validated by Routes::Validate/Overlays::Validate/Dimension::Validate and RouteShell::Table::Validate, rendered through Common::Domain::Route::Project::{RoutePolicies,RouteCatalog,RoutePresets,Profiles,ProfileRoutes,Overlays,Dimension_TypeScript} and Common::Domain::RouteShell::Project::{ShellTable,ShellVariants}",

			Inputs: &[
				"Element/Common/Configuration/Source/Domain/Route",
				"Element/Common/Configuration/Source/Domain/RouteShell",
			],

			Outputs: &[
				"Element/Cocoon/Source/Configuration/Route/Value/RoutePolicies.ts",
				"Element/Sky/Source/Shell/RouteShell/Value/ShellTable.ts",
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

			Effect: "Emit the Cocoon route-policy table and Wind route catalog and presets from the Common route table when their bytes differ",

			Gate: "CodegenCheck",

			Verb: "Route",

			Renderers: &[
				"Element/Maintain/CodegenRoute/Source/Route.rs",
				"Element/Common/Configuration/Source/Domain/Route/Project.rs",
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

			Model: "Common::Domain::WindBridge::{Tiles,Redirects} schema rows validated by Tiles::Validate/Redirects::Validate and rendered through the TypeScript Syntactic machine",

			Inputs: &["Element/Common/Configuration/Source/Domain/WindBridge"],

			Outputs: &[
				"Element/Wind/Source/Registry/Tiles/Generated/WindTiles.ts",
				"Element/Wind/Source/Shim/Generated/ServiceRedirects.ts",
			],

			Renderer: "Raw",

			Effect: "Emit the Wind bridge tile rows and the swallowed-method redirect rows from the Common WindBridge schema when their bytes differ",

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
			ID: "Maintain.Codegen.Framework",

			Owner: "Maintain",

			Producer: "Maintain Codegen Framework",

			Source: "Element/Maintain/CodegenFramework/Source/Framework.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Framework/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Framework",

			Policy: "CheckedIn",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Carrier::Ontology::Framework::Seed_Descriptors validated by Validate_Register and rendered through CodegenFramework::Framework::Render",

			Inputs: &[
				"Substrate/Carrier/Source/Ontology/Framework.rs",
				"Element/Maintain/CodegenFramework/Source",
			],

			Outputs: &["Documentation/GitHub/FrameworkRegister.md"],

			Renderer: "Raw",

			Effect: "Emit the human-readable framework register document from the Carrier framework descriptor rows when its bytes differ",

			Gate: "CodegenCheck",

			Verb: "Framework",

			Renderers: &[
				"Element/Maintain/CodegenFramework/Source/Framework.rs",
			],

			Mechanism: Mechanism::Report,

			Language: Language::Other,
		},
		Generator {
			ID: "Maintain.Codegen.Alembic",

			Owner: "Maintain",

			Producer: "Maintain Codegen Alembic",

			Source: "Element/Maintain/CodegenFramework/Source/AlembicRegister.rs",

			Version: "1.0.0",

			Schema: "Land.Codegen.Alembic/1",

			Certificate: "",

			Regen: "cargo run -q -p Maintain -- Codegen Alembic",

			Policy: "Mixed",

			Certificate_Policy: "GateOnly",

			Status: "Registered",

			Model: "Carrier::AlembicModel::Seed_Register validated by CodegenFramework::AlembicRegister::Validate_Register and rendered through CodegenFramework::AlembicRegister::{Render_Register,Render_TypeScript_Interface,Render_TypeScript_Function}; published as Store::Derived::Kind::{AlembicFlow,AlembicBenchmarkReport} rows",

			Inputs: &[
				"Substrate/Carrier/Source/AlembicModel.rs",
				"Element/Maintain/CodegenFramework/Source",
			],

			Outputs: &[
				"Documentation/GitHub/AlembicRegister.md",
				"Element/Common/TypeScript/Interface/Alembic.ts",
				"Element/Common/TypeScript/Function/Alembic.ts",
				"Target/Knowledge.redb#DerivedAlembicFlow",
				"Target/Knowledge.redb#DerivedAlembicBenchmarkReport",
			],

			Renderer: "Raw",

			Effect: "Emit the Alembic Register document and TypeScript mirror from the Carrier Alembic rows when their bytes differ and publish the derived alembic flow and benchmark report rows",

			Gate: "CodegenCheck",

			Verb: "Alembic",

			Renderers: &[
				"Element/Maintain/CodegenFramework/Source/AlembicRegister.rs",
			],

			Mechanism: Mechanism::Syntactic,

			Language: Language::TypeScript,
		},
	];

	ROWS
}

use crate::Generator::Struct as Generator;
use crate::Generator::Language::Enum as Language;
use crate::Generator::Mechanism::Enum as Mechanism;
