//! # Knowledge::Workaround: declare the workaround rows Maintain authors
//!
//! ## What this is
//!
//! The `Workaround` rows Maintain writes into the knowledge store: one record
//! per declared symptom kept because a walker, digester, deriver or owner is
//! still improper, with its kind, regime, cause, retirement condition, witness
//! and evidence.
//!
//! ## Why it exists
//!
//! A workaround kept only in code is invisible debt. Maintain owns discovery
//! and derivation, so the declared rows are authored here and written through
//! `Store::Workaround::Write_With` with coverage counters; each Element then
//! renders its own `Model/Workarounds.md` from the store.
//!
//! ## What it refuses
//!
//! - A row without a cause, retirement condition or witness: refused by
//!   `Store::Workaround::Validate` at write.
//! - A regime token outside the declared `Connective::Regime` axes: refused by
//!   the same validation.
//! - A silent skip: the write reports the count it wrote.

use std::path::Path;

use Store::{Obligation::Type as Obligation, Workaround::Type};

/// The declared workaround rows.
pub fn Rows() -> Vec<Type> {
	vec![
		Type {
			Id:String::from("Rest/Extension.Shared_Alias"),

			Element:String::from("Rest"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from(
				"Element/Rest/Configuration/Source/Extension/Packages.rs",
			),

			Mechanism:String::from("substitute"),

			Cause:String::from("Obligation/Extension::Shared_Alias"),

			Retire:String::from(
				"derive the runtime requirement \
				 (node_modules/typescript/lib/tsserver.js) from the \
				 extension's own manifest/source and select the distribution \
				 by it",
			),

			Witness:String::from("Rest/Test/Extension::Runtime_Entry_Exists"),

			Evidence:String::from(
				"Element/Rest/Configuration/Source/Extension/Packages.rs:\
				 Extension::Catalog::Shared",
			),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Rest/Extensions.GitHub_Excluded"),

			Element:String::from("Rest"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from(
				"Element/Rest/Configuration/Source/Exclude/Family.rs",
			),

			Mechanism:String::from("exclude"),

			Cause:String::from(
				"Obligation/Extension::Shared_Dependency_Conflict",
			),

			Retire:String::from(
				"per-extension dependency resolution or per-extension \
				 bundling, as upstream does",
			),

			Witness:String::from(
				"Rest/Test/Extension::Excluded_Extensions_Have_No_Row",
			),

			Evidence:String::from(
				"Element/Rest/Configuration/Source/Exclude/Family.rs:BuiltIn",
			),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Rest/Manifest.Location_And_Staging"),

			Element:String::from("Rest"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from(
				"Element/Rest/Configuration/Source/Extension.rs",
			),

			Mechanism:String::from("rewrite"),

			Cause:String::from("Obligation/Extension::Location_Authority"),

			Retire:String::from(
				"scanner owns extension location; the manifest is a manifest \
				 cache only",
			),

			Witness:String::from(
				"Rest/Test/Extension::Manifest_Has_No_Staging_Path",
			),

			Evidence:String::from(
				"Element/Rest/Configuration/Source/Extension.rs:Scan",
			),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Rest/Enablement.Mirror"),

			Element:String::from("Rest"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from(
				"Element/Rest/Configuration/Source/Rewrite/Programs/Enablement",
			),

			Mechanism:String::from("mirror"),

			Cause:String::from("Obligation/Extension::Enablement_Owner"),

			Retire:String::from(
				"one extension-management owner for enablement state",
			),

			Witness:String::from("Rest/Test/Enablement::Single_Owner"),

			Evidence:String::from(
				"Element/Rest/Configuration/Source/Rewrite/Enablement.rs",
			),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Rest/Server.Builtin_Filter"),

			Element:String::from("Rest"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from(
				"Element/Rest/Configuration/Source/Server/Dependency.rs",
			),

			Mechanism:String::from("filter"),

			Cause:String::from("Obligation/Walker::Specifier_Classification"),

			Retire:String::from(
				"classify language/host builtins in the walker at collection",
			),

			Witness:String::from("Rest/Test/Server::No_Builtin_Placements"),

			Evidence:String::from(
				"Element/Rest/Configuration/Source/Server/Dependency.rs",
			),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Worker/Build.Define_Escape"),

			Element:String::from("Worker"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from("Element/Worker/Source/prepublishOnly.sh"),

			Mechanism:String::from("esbuild"),

			Cause:String::from("Obligation/Compiler::Define"),

			Retire:String::from(
				"Rest gains --define and Worker compiles through \
				 Compiler=Rest with a byte-identical tree",
			),

			Witness:String::from(
				"Worker/Test/Telemetry::Defines_Survive_Rest_Compile",
			),

			Evidence:String::from(
				"Element/Worker/Source/prepublishOnly.sh:Rest has no --define",
			),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Cocoon/Build.Esbuild_Self_Compile"),

			Element:String::from("Cocoon"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from("Element/Cocoon/Source/prepublishOnly.sh"),

			Mechanism:String::from("esbuild"),

			Cause:String::from("Obligation/Compiler::Per_Element_ESBuild"),

			Retire:String::from(
				"Cocoon compiled by Rest (Compiler=Rest); committed \
				 Configuration/ESBuild generated files removed",
			),

			Witness:String::from("Cocoon/Test/Build::Rest_Compiles_Tree"),

			Evidence:String::from("Element/Cocoon/Source/prepublishOnly.sh"),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Wind/Build.Esbuild_Default"),

			Element:String::from("Wind"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from("Element/Wind/Source/prepublishOnly.sh"),

			Mechanism:String::from("esbuild"),

			Cause:String::from("Obligation/Compiler::Per_Element_ESBuild"),

			Retire:String::from(
				"Rest becomes Wind's default compiler (Compiler=Rest) and the \
				 esbuild default is removed",
			),

			Witness:String::from("Wind/Test/Build::Rest_Default_Compiles"),

			Evidence:String::from("Element/Wind/Source/prepublishOnly.sh"),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Common/Build.Esbuild_Compile"),

			Element:String::from("Common"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from("Element/Common/package.json"),

			Mechanism:String::from("esbuild"),

			Cause:String::from("Obligation/Compiler::Per_Element_ESBuild"),

			Retire:String::from(
				"Common's prepublishOnly compiles through Rest and the \
				 per-Element esbuild config is removed",
			),

			Witness:String::from("Common/Test/Build::Rest_Compiles"),

			Evidence:String::from("Element/Common/package.json:prepublishOnly"),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Grove/Transport.WASM_Mock_Response"),

			Element:String::from("Grove"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from(
				"Element/Grove/Configuration/Source/Transport/WASMTransport.rs",
			),

			Mechanism:String::from("stub"),

			Cause:String::from("Obligation/Grove::WASM_Invoke"),

			Retire:String::from(
				"call the loaded WASM function and return its bytes",
			),

			Witness:String::from("Grove/Test/WASM::Invoke_Calls_Function"),

			Evidence:String::from(
				"Element/Grove/Configuration/Source/Transport/WASMTransport.\
				 rs:270",
			),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Grove/Host.Dropped_Receiver"),

			Element:String::from("Grove"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from(
				"Element/Grove/Configuration/Source/WASM/HostBridge.rs",
			),

			Mechanism:String::from("stub"),

			Cause:String::from("Obligation/Grove::Host_Bridge"),

			Retire:String::from("wire host_to_wasm and dispatch callbacks"),

			Witness:String::from("Grove/Test/HostBridge::Callbacks_Dispatch"),

			Evidence:String::from(
				"Element/Grove/Configuration/Source/WASM/HostBridge.rs:253",
			),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Air/HealthCheck.Simulated_Auth"),

			Element:String::from("Air"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from(
				"Element/Air/Configuration/Source/HealthCheck/\
				 HealthCheckManager.rs",
			),

			Mechanism:String::from("stub"),

			Cause:String::from("Obligation/Air::Auth_Health_Probe"),

			Retire:String::from(
				"probe the authentication process/endpoint and token store",
			),

			Witness:String::from(
				"Air/Test/HealthCheck::Auth_Probe_Reflects_Service",
			),

			Evidence:String::from(
				"Element/Air/Configuration/Source/HealthCheck/\
				 HealthCheckManager.rs:186",
			),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Sky/Build.Inline_Transforms"),

			Element:String::from("Sky"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from("Element/Sky/astro.config.ts"),

			Mechanism:String::from("rewrite"),

			Cause:String::from("Obligation/Rest::Rewrite_Transforms"),

			Retire:String::from(
				"move the three writeFile patches (WorkbenchJS, \
				 DesktopMainJS, page HTML) into Rest Rewrite modules with \
				 markers and idempotence tests",
			),

			Witness:String::from(
				"Rest/Test/Rewrite::Transforms_Are_Idempotent",
			),

			Evidence:String::from("Element/Sky/astro.config.ts:518"),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
		Type {
			Id:String::from("Mountain/Process.Bootstrap_Layout_Probe"),

			Element:String::from("Mountain"),

			Kind:String::from("Workaround"),

			Regime:Vec::new(),

			Target:String::from(
				"Element/Mountain/Configuration/Source/ProcessManagement/\
				 CocoonManagement/ResolveBootstrapScript.rs",
			),

			Mechanism:String::from("probe"),

			Cause:String::from("Obligation/Packaging::Layout_Authority"),

			Retire:String::from(
				"read the bootstrap location from HostEntry/Placement rows \
				 instead of path walking and script hints",
			),

			Witness:String::from(
				"Mountain/Test/Bootstrap::Location_From_HostEntry",
			),

			Evidence:String::from(
				"Element/Mountain/Configuration/Source/ProcessManagement/\
				 CocoonManagement/ResolveBootstrapScript.rs:75",
			),

			Status:String::from("Open"),

			Derivation:String::from("maintain:workaround"),
		},
	]
}

/// The obligations the declared workaround causes name.
pub fn Obligations() -> Vec<Obligation> {
	vec![
		Obligation {
			Id:String::from("Extension::Shared_Alias"),

			Element:String::from("Rest"),

			Subject:String::from(
				"Extension::Catalog::Shared digests the pinned editor's \
				 typecheck alias (typescript -> npm:@typescript/typescript6) \
				 as the runtime tsserver",
			),

			Detail:String::from(
				"@typescript/typescript6 ships no lib/tsserver.js; the \
				 installed typescript@6.0.3 does. The runtime requirement \
				 must be derived from the extension's own manifest/source and \
				 the distribution selected by it.",
			),

			Gate:String::from("cargo test -p Rest --test Extension"),

			Status:String::from("Open"),
		},
		Obligation {
			Id:String::from("Extension::Shared_Dependency_Conflict"),

			Element:String::from("Rest"),

			Subject:String::from(
				"one shared extensions/node_modules for every built-in \
				 extension",
			),

			Detail:String::from(
				"one shared extensions/node_modules cannot carry \
				 @vscode/extension-telemetry@0.9 (git, markdown, typescript) \
				 and @1.0 (github) at once; per-extension dependency \
				 resolution or per-extension bundling is needed, as upstream \
				 does.",
			),

			Gate:String::from("cargo test -p Rest --test Extension"),

			Status:String::from("Open"),
		},
		Obligation {
			Id:String::from("Extension::Location_Authority"),

			Element:String::from("Rest"),

			Subject:String::from(
				"extensions.manifest.json doubles as location authority and \
				 records build-time staging paths",
			),

			Detail:String::from(
				"the scanner owns extension location; the manifest is a \
				 manifest cache only and must not carry the staging path or \
				 the builtin flag as location.",
			),

			Gate:String::from("cargo test -p Rest --test Extension"),

			Status:String::from("Open"),
		},
		Obligation {
			Id:String::from("Extension::Enablement_Owner"),

			Element:String::from("Rest"),

			Subject:String::from(
				"extensionsIdentifiers/disabled mirrored between the \
				 workbench (IndexedDB) and Mountain's memento",
			),

			Detail:String::from(
				"two owners for one fact: the workbench keeps enablement in \
				 IndexedDB, Mountain keeps a copy in its memento, mirrored \
				 over MountainIPCInvoke(\"extensions:setDisabled\"). One \
				 extension-management owner is needed.",
			),

			Gate:String::from("cargo test -p Rest --test Model"),

			Status:String::from("Open"),
		},
		Obligation {
			Id:String::from("Walker::Specifier_Classification"),

			Element:String::from("Rest"),

			Subject:String::from(
				"the node-server dependency walker treats every bare \
				 specifier as an npm package",
			),

			Detail:String::from(
				"language/host builtins (fs, path, crypto, electron, ...) are \
				 classified by a filter after collection; the walker must \
				 classify them at collection.",
			),

			Gate:String::from("cargo test -p Rest --test Server"),

			Status:String::from("Open"),
		},
		Obligation {
			Id:String::from("Compiler::Define"),

			Element:String::from("Rest"),

			Subject:String::from(
				"Rest compiler has no --define option, so Worker keeps \
				 __DEV__ and __INCREMENT__ by compiling with esbuild",
			),

			Detail:String::from(
				"add --define to Rest's compiler options and let \
				 Compiler=Rest emit the same defines so the Worker esbuild \
				 branch returns.",
			),

			Gate:String::from("cargo test -p Rest --test Compile"),

			Status:String::from("Open"),
		},
		Obligation {
			Id:String::from("Compiler::Per_Element_ESBuild"),

			Element:String::from("Rest"),

			Subject:String::from(
				"Cocoon, Wind, Worker and Common compile themselves with \
				 @playform/build esbuild and commit generated \
				 Configuration/ESBuild output",
			),

			Detail:String::from(
				"compilation belongs to Rest (or one declared build target): \
				 remove per-Element ESBuild configs, prepublishOnly esbuild \
				 scripts and committed generated JS once Rest compiles each \
				 tree.",
			),

			Gate:String::from("cargo test -p Rest --test Compile"),

			Status:String::from("Open"),
		},
		Obligation {
			Id:String::from("Grove::WASM_Invoke"),

			Element:String::from("Grove"),

			Subject:String::from(
				"WASMTransport::Call returns a mock Bytes::new() response",
			),

			Detail:String::from(
				"invoke the loaded module's exported function through the \
				 WASM engine and return its result; keep stats recording.",
			),

			Gate:String::from("cargo test -p Grove"),

			Status:String::from("Open"),
		},
		Obligation {
			Id:String::from("Grove::Host_Bridge"),

			Element:String::from("Grove"),

			Subject:String::from(
				"HostBridgeImpl::new drops host_to_wasm_rx to avoid unused \
				 warnings",
			),

			Detail:String::from(
				"wire the host-to-wasm channel and dispatch host functions \
				 and callbacks instead of dropping the receiver.",
			),

			Gate:String::from("cargo test -p Grove"),

			Status:String::from("Open"),
		},
		Obligation {
			Id:String::from("Air::Auth_Health_Probe"),

			Element:String::from("Air"),

			Subject:String::from(
				"CheckAuthenticationService simulates a 50ms sleep instead of \
				 probing the service",
			),

			Detail:String::from(
				"check the authentication process/endpoint and token store \
				 instead of simulating a health check.",
			),

			Gate:String::from("cargo test -p Air"),

			Status:String::from("Open"),
		},
		Obligation {
			Id:String::from("Rest::Rewrite_Transforms"),

			Element:String::from("Rest"),

			Subject:String::from(
				"Sky's astro.config.ts still patches WorkbenchJS, \
				 DesktopMainJS and page HTML with inline writeFile calls",
			),

			Detail:String::from(
				"move the three transforms into Rest Rewrite modules with \
				 markers and idempotence tests; the Sky hook only invokes \
				 Rest.",
			),

			Gate:String::from("cargo test -p Rest --test Realize"),

			Status:String::from("Open"),
		},
		Obligation {
			Id:String::from("Packaging::Layout_Authority"),

			Element:String::from("Maintain"),

			Subject:String::from(
				"Mountain's ResolveBootstrapScript walks Cocoon/Target paths \
				 and embeds prepublishOnly hints",
			),

			Detail:String::from(
				"read the bootstrap location from the declared \
				 HostEntry/Placement rows so packaging layout has one owner.",
			),

			Gate:String::from("cargo test -p Maintain"),

			Status:String::from("Open"),
		},
	]
}

/// Write the declared workaround rows and their obligation causes into the
/// store and report how many of each were written.
pub fn Fn(Store:&Path) -> Result<(usize, usize), String> {
	let Rows = Rows();

	let Causes = Obligations();

	let Obligation_Count = Store::Obligation::Write(Store, &Causes)?;

	let Count = Store::Workaround::Write_With(
		Store,
		&Rows,
		Rows.len(),
		0,
		"maintain:workaround",
		"workarounds",
	)?;

	Ok((Count, Obligation_Count))
}
