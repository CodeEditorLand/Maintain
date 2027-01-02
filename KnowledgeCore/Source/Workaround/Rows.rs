//! # Knowledge::Workaround::Rows: the declared workaround rows Maintain authors
//!
//! Evidence and Target anchors name stable file paths, symbols or keys, never
//! line numbers.

/// The declared workaround rows.
pub fn Fn() -> Vec<Type> {
	vec![
		Type {
			ID: String::from("Rest/Extension.Shared_Alias"),

			Element: String::from("Rest"),

			Kind: String::from("Workaround"),

			Regime: Vec::new(),

			Target: String::from(
				"Element/Rest/Configuration/Source/Extension/Packages.rs",
			),

			Mechanism: String::from("substitute"),

			Cause: String::from("Obligation/Extension::Shared_Alias"),

			Retire: String::from(
				"derive the runtime requirement \
				 (node_modules/typescript/lib/tsserver.js) from the \
				 extension's own manifest/source and select the distribution \
				 by it",
			),

			Witness: String::from("Rest/Test/Extension::Runtime_Entry_Exists"),

			Evidence: String::from(
				"Element/Rest/Configuration/Source/Extension/Packages.rs:\
				 Extension::Catalog::Shared",
			),

			Status: String::from("Open"),

			Derivation: String::from("maintain:workaround"),
		},
		Type {
			ID: String::from("Rest/Extensions.GitHub_Excluded"),

			Element: String::from("Rest"),

			Kind: String::from("Workaround"),

			Regime: Vec::new(),

			Target: String::from(
				"Element/Rest/Configuration/Source/Exclude/Family.rs",
			),

			Mechanism: String::from("exclude"),

			Cause: String::from(
				"Obligation/Extension::Shared_Dependency_Conflict",
			),

			Retire: String::from(
				"per-extension dependency resolution or per-extension \
				 bundling, as upstream does (landed: github stays an ESM \
				 package and Extension::Packages writes a per-extension \
				 telemetry compatibility facade over the installed 0.9.x \
				 reporter)",
			),

			Witness: String::from(
				"Rest/Test/Extension::Excluded_Extensions_Have_No_Row",
			),

			Evidence: String::from(
				"Element/Rest/Configuration/Source/Extension/Packages/\
				 Compatibility.rs; Element/Rest/Configuration/Source/\
				 Extension/Compile.rs:Package_Is_Module",
			),

			Status: String::from("Retired"),

			Derivation: String::from("maintain:workaround"),
		},
		Type {
			ID: String::from("Rest/Manifest.Location_And_Staging"),

			Element: String::from("Rest"),

			Kind: String::from("Workaround"),

			Regime: Vec::new(),

			Target: String::from(
				"Element/Rest/Configuration/Source/Extension.rs",
			),

			Mechanism: String::from("rewrite"),

			Cause: String::from("Obligation/Extension::Location_Authority"),

			Retire: String::from(
				"scanner owns extension location; the manifest is a manifest \
				 cache only",
			),

			Witness: String::from(
				"Rest/Test/Extension::Manifest_Has_No_Staging_Path",
			),

			Evidence: String::from(
				"Element/Rest/Configuration/Source/Extension/Manifest/Scan.rs",
			),

			Status: String::from("Open"),

			Derivation: String::from("maintain:workaround"),
		},
		Type {
			ID: String::from("Rest/Enablement.Mirror"),

			Element: String::from("Rest"),

			Kind: String::from("Workaround"),

			Regime: Vec::new(),

			Target: String::from(
				"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Enablement.rs",
			),

			Mechanism: String::from("mirror"),

			Cause: String::from("Obligation/Extension::Enablement_Owner"),

			Retire: String::from(
				"one extension-management owner for enablement state",
			),

			Witness: String::from("Rest/Test/Enablement::Single_Owner"),

			Evidence: String::from(
				"Element/Rest/Configuration/Source/Rewrite/Shapes/Program/Enablement.rs",
			),

			Status: String::from("Open"),

			Derivation: String::from("maintain:workaround"),
		},
		Type {
			ID: String::from("Rest/Server.Builtin_Filter"),

			Element: String::from("Rest"),

			Kind: String::from("Workaround"),

			Regime: Vec::new(),

			Target: String::from(
				"Element/Rest/Configuration/Source/Server/Dependency.rs",
			),

			Mechanism: String::from("filter"),

			Cause: String::from("Obligation/Walker::Specifier_Classification"),

			Retire: String::from(
				"classify language/host builtins in the walker at collection",
			),

			Witness: String::from("Rest/Test/Server::No_Builtin_Placements"),

			Evidence: String::from(
				"Element/Rest/Configuration/Source/Server/Dependency.rs",
			),

			Status: String::from("Open"),

			Derivation: String::from("maintain:workaround"),
		},
		Type {
			ID: String::from("Worker/Build.Define_Escape"),

			Element: String::from("Worker"),

			Kind: String::from("Workaround"),

			Regime: Vec::new(),

			Target: String::from("Element/Worker/Source/prepublishOnly.sh"),

			Mechanism: String::from("esbuild"),

			Cause: String::from("Obligation/Compiler::Define"),

			Retire: String::from(
				"Rest gains --define and Worker compiles through \
				 Compiler=Rest with a byte-identical tree",
			),

			Witness: String::from(
				"Worker/Test/Telemetry::Defines_Survive_Rest_Compile",
			),

			Evidence: String::from(
				"Element/Worker/Source/prepublishOnly.sh:Rest has no --define \
				 (migration landed)",
			),

			Status: String::from("Retired"),

			Derivation: String::from("maintain:workaround"),
		},
		Type {
			ID: String::from("Wind/Build.Esbuild_Default"),

			Element: String::from("Wind"),

			Kind: String::from("Workaround"),

			Regime: Vec::new(),

			Target: String::from("Element/Wind/Source/prepublishOnly.sh"),

			Mechanism: String::from("esbuild"),

			Cause: String::from("Obligation/Compiler::Per_Element_ESBuild"),

			Retire: String::from(
				"Rest becomes Wind's default compiler (Compiler=Rest) and the \
				 esbuild default is removed",
			),

			Witness: String::from("Wind/Test/Build::Rest_Default_Compiles"),

			Evidence: String::from(
				"Element/Wind/Source/prepublishOnly.sh (migration landed)",
			),

			Status: String::from("Retired"),

			Derivation: String::from("maintain:workaround"),
		},
		Type {
			ID: String::from("Common/Build.Esbuild_Compile"),

			Element: String::from("Common"),

			Kind: String::from("Workaround"),

			Regime: Vec::new(),

			Target: String::from("Element/Common/package.json"),

			Mechanism: String::from("esbuild"),

			Cause: String::from("Obligation/Compiler::Per_Element_ESBuild"),

			Retire: String::from(
				"Common's prepublishOnly compiles through Rest and the \
				 per-Element esbuild config is removed",
			),

			Witness: String::from("Common/Test/Build::Rest_Compiles"),

			Evidence: String::from(
				"Element/Common/package.json:prepublishOnly (migration landed)",
			),

			Status: String::from("Retired"),

			Derivation: String::from("maintain:workaround"),
		},
		Type {
			ID: String::from("Grove/Transport.WASM_Mock_Response"),

			Element: String::from("Grove"),

			Kind: String::from("Workaround"),

			Regime: Vec::new(),

			Target: String::from(
				"Element/Grove/Configuration/Source/Transport/Channel/WASMTransport.rs",
			),

			Mechanism: String::from("stub"),

			Cause: String::from("Obligation/Grove::WASM_Invoke"),

			Retire: String::from(
				"call the loaded WASM function and return its bytes",
			),

			Witness: String::from("Grove/Test/WASM::Invoke_Calls_Function"),

			Evidence: String::from(
				"Element/Grove/Configuration/Source/Transport/Channel/\
				 WASMTransport/Methods/Execution/CallWASMFunction.rs#\
				 ChannelWASMTransport::CallWASMFunction; Element/Grove/\
				 Configuration/Source/Transport/Channel/WASMTransport/\
				 Test.rs#test_call_wasm_function_invokes_export",
			),

			Status: String::from("Retired"),

			Derivation: String::from("maintain:workaround"),
		},
		Type {
			ID: String::from("Grove/Host.Dropped_Receiver"),

			Element: String::from("Grove"),

			Kind: String::from("Workaround"),

			Regime: Vec::new(),

			Target: String::from(
				"Element/Grove/Configuration/Source/WASM/Bridge/HostBridge.rs",
			),

			Mechanism: String::from("stub"),

			Cause: String::from("Obligation/Grove::Host_Bridge"),

			Retire: String::from("wire host_to_wasm and dispatch callbacks"),

			Witness: String::from("Grove/Test/HostBridge::Callbacks_Dispatch"),

			Evidence: String::from(
				"Element/Grove/Configuration/Source/WASM/Bridge/HostBridge/\
				 Methods/Construction/New.rs#BridgeHostBridge::new; \
				 Element/Grove/Configuration/Source/WASM/Bridge/HostBridge/\
				 Test.rs#test_send_to_wasm_roundtrip; \
				 Element/Grove/Configuration/Source/WASM/Bridge/HostBridge/\
				 Test.rs#BridgeHostBridge",
			),

			Status: String::from("Retired"),

			Derivation: String::from("maintain:workaround"),
		},
		Type {
			ID: String::from("Air/HealthCheck.Simulated_Auth"),

			Element: String::from("Air"),

			Kind: String::from("Workaround"),

			Regime: Vec::new(),

			Target: String::from(
				"Element/Air/Configuration/Source/HealthCheck/Manager/\
				 HealthCheckManager/New/Check/CheckAuthenticationService.rs",
			),

			Mechanism: String::from("stub"),

			Cause: String::from("Obligation/Air::Auth_Health_Probe"),

			Retire: String::from(
				"probe the authentication process/endpoint and token store",
			),

			Witness: String::from(
				"Air/Test/HealthCheck::Auth_Probe_Reflects_Service",
			),

			Evidence: String::from(
				"Element/Air/Configuration/Source/HealthCheck/Manager/\
				 HealthCheckManager/New/Check/CheckAuthenticationService.rs#\
				 ManagerHealthCheckManager::CheckAuthenticationService; \
				 Element/Air/Configuration/Source/HealthCheck/Manager/\
				 HealthCheckManager/New/New/ProbeServiceStatus.rs#\
				 ManagerHealthCheckManager::ProbeServiceStatus",
			),

			Status: String::from("Retired"),

			Derivation: String::from("maintain:workaround"),
		},
		Type {
			ID: String::from("Sky/Build.Inline_Transforms"),

			Element: String::from("Sky"),

			Kind: String::from("Workaround"),

			Regime: Vec::new(),

			Target: String::from("Element/Sky/astro.config.ts"),

			Mechanism: String::from("rewrite"),

			Cause: String::from("Obligation/Rest::Rewrite_Transforms"),

			Retire: String::from(
				"move the three writeFile patches (WorkbenchJS, \
				 DesktopMainJS, page HTML) into Rest Rewrite modules with \
				 markers and idempotence tests (landed: Rest \
				 Rewrite::Shapes::Payload prepends the workbench payloads, \
				 Rewrite::Shapes::Program owns the desktop.main.js sets and \
				 Rewrite::Shapes::Webview owns the pre/index.html patches; \
				 Sky keeps only its InjectModulePreload page-shell step)",
			),

			Witness: String::from(
				"Rest/Test/Rewrite::Transforms_Are_Idempotent",
			),

			Evidence: String::from(
				"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/\
				 Entry/Workbench_Entries.rs#Workbench_Entries::Const; \
				 Element/Rest/Configuration/Source/Rewrite/Shapes/Program/\
				 Contract/Sets.rs#Sets::Const; Element/Rest/Configuration/\
				 Source/Rewrite/Shapes/Webview/Contract/\
				 Pre_Index_Suffix.rs#Pre_Index_Suffix::Const; \
				 Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/\
				 Tests/Apply_Prepends_All_Entry_Payload_Once.rs#\
				 Apply_Prepends_All_Entry_Payload_Once; \
				 Element/Rest/Test/Rewrite/Program/Checkpoint/\
				 CheckpointMarksWrapEveryAnchorOnce.rs#\
				 CheckpointMarksWrapEveryAnchorOnce::Fn; Element/Rest/\
				 Configuration/Source/Rewrite/Shapes/Webview/Tests/\
				 Pre_Index_Rewrites_Every_Patch_And_Second_Run_Is_Satisfied.rs#\
				 Pre_Index_Rewrites_Every_Patch_And_Second_Run_Is_Satisfied",
			),

			Status: String::from("Retired"),

			Derivation: String::from("maintain:workaround"),
		},
		Type {
			ID: String::from("Mountain/Process.Bootstrap_Layout_Probe"),

			Element: String::from("Mountain"),

			Kind: String::from("Workaround"),

			Regime: Vec::new(),

			Target: String::from(
				"Element/Mountain/Configuration/Source/ProcessManagement/\
				 CocoonManagement/Launch/ResolveBootstrapScript.rs",
			),

			Mechanism: String::from("probe"),

			Cause: String::from("Obligation/Packaging::Layout_Authority"),

			Retire: String::from(
				"read the bootstrap location from HostEntry/Placement rows \
				 instead of path walking and script hints",
			),

			Witness: String::from(
				"Mountain/Test/Bootstrap::Location_From_HostEntry",
			),

			Evidence: String::from(
				"Element/Mountain/Configuration/Source/ProcessManagement/\
				 CocoonManagement/Launch/ResolveBootstrapScript.rs#\
				 ResolveBootstrapScript::Fn",
			),

			Status: String::from("Open"),

			Derivation: String::from("maintain:workaround"),
		},
	]
}

use Store::Workflow::Workaround::Type;
