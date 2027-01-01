//! # Knowledge::Workaround::Obligations: the obligations the declared workaround causes name

/// The obligations the declared workaround causes name.
pub fn Fn() -> Vec<Obligation> {
	vec![
		Obligation {
			ID: String::from("Extension::Shared_Alias"),

			Element: String::from("Rest"),

			Subject: String::from(
				"Extension::Catalog::Shared digests the pinned editor's \
				 typecheck alias (typescript -> npm:@typescript/typescript6) \
				 as the runtime tsserver",
			),

			Detail: String::from(
				"@typescript/typescript6 ships no lib/tsserver.js; the \
				 installed typescript@6.0.3 does. The runtime requirement \
				 must be derived from the extension's own manifest/source and \
				 the distribution selected by it.",
			),

			Gate: String::from("cargo test -p Rest --test Extension"),

			Status: String::from("Open"),
		},
		Obligation {
			ID: String::from("Extension::Shared_Dependency_Conflict"),

			Element: String::from("Rest"),

			Subject: String::from(
				"one shared extensions/node_modules for every built-in \
				 extension",
			),

			Detail: String::from(
				"one shared extensions/node_modules cannot carry \
				 @vscode/extension-telemetry@0.9 (git, markdown, typescript) \
				 and @1.0 (github) at once; per-extension dependency \
				 resolution or per-extension bundling is needed, as upstream \
				 does. Land resolves it with per-extension scoped placement \
				 and a github-only compatibility facade over the installed \
				 0.9.x reporter (Extension::Packages::Compatibility).",
			),

			Gate: String::from("cargo test -p Rest --test Extension"),

			Status: String::from("Closed"),
		},
		Obligation {
			ID: String::from("Extension::Location_Authority"),

			Element: String::from("Rest"),

			Subject: String::from(
				"extensions.manifest.json doubles as location authority and \
				 records build-time staging paths",
			),

			Detail: String::from(
				"the scanner owns extension location; the manifest is a \
				 manifest cache only and must not carry the staging path or \
				 the builtin flag as location.",
			),

			Gate: String::from("cargo test -p Rest --test Extension"),

			Status: String::from("Open"),
		},
		Obligation {
			ID: String::from("Extension::Enablement_Owner"),

			Element: String::from("Rest"),

			Subject: String::from(
				"extensionsIdentifiers/disabled mirrored between the \
				 workbench (IndexedDB) and Mountain's memento",
			),

			Detail: String::from(
				"two owners for one fact: the workbench keeps enablement in \
				 IndexedDB, Mountain keeps a copy in its memento, mirrored \
				 over MountainIPCInvoke(\"extensions:setDisabled\"). One \
				 extension-management owner is needed.",
			),

			Gate: String::from("cargo test -p Rest --test Model"),

			Status: String::from("Open"),
		},
		Obligation {
			ID: String::from("Walker::Specifier_Classification"),

			Element: String::from("Rest"),

			Subject: String::from(
				"the node-server dependency walker treats every bare \
				 specifier as an npm package",
			),

			Detail: String::from(
				"language/host builtins (fs, path, crypto, electron, ...) are \
				 classified by a filter after collection; the walker must \
				 classify them at collection.",
			),

			Gate: String::from("cargo test -p Rest --test Server"),

			Status: String::from("Open"),
		},
		Obligation {
			ID: String::from("Compiler::Define"),

			Element: String::from("Rest"),

			Subject: String::from(
				"Rest compiler has no --define option, so Worker keeps \
				 __DEV__ and __INCREMENT__ by compiling with esbuild",
			),

			Detail: String::from(
				"add --define to Rest's compiler options and let \
				 Compiler=Rest emit the same defines so the Worker esbuild \
				 branch returns (migration landed).",
			),

			Gate: String::from("cargo test -p Rest --test Compile"),

			Status: String::from("Closed"),
		},
		Obligation {
			ID: String::from("Compiler::Per_Element_ESBuild"),

			Element: String::from("Rest"),

			Subject: String::from(
				"Cocoon, Wind, Worker and Common compile themselves with \
				 @playform/build esbuild and commit generated \
				 Configuration/ESBuild output",
			),

			Detail: String::from(
				"compilation belongs to Rest (or one declared build target): \
				 remove per-Element ESBuild configs, prepublishOnly esbuild \
				 scripts and committed generated JS once Rest compiles each \
				 tree (migration landed).",
			),

			Gate: String::from("cargo test -p Rest --test Compile"),

			Status: String::from("Closed"),
		},
		Obligation {
			ID: String::from("Grove::WASM_Invoke"),

			Element: String::from("Grove"),

			Subject: String::from(
				"WASMTransport::Call returns a mock Bytes::new() response",
			),

			Detail: String::from(
				"invoke the loaded module's exported function through the \
				 WASM engine and return its result; keep stats recording.",
			),

			Gate: String::from("cargo test -p Grove"),

			Status: String::from("Closed"),
		},
		Obligation {
			ID: String::from("Grove::Host_Bridge"),

			Element: String::from("Grove"),

			Subject: String::from(
				"HostBridgeImpl::new drops host_to_wasm_rx to avoid unused \
				 warnings",
			),

			Detail: String::from(
				"wire the host-to-wasm channel and dispatch host functions \
				 and callbacks instead of dropping the receiver.",
			),

			Gate: String::from("cargo test -p Grove"),

			Status: String::from("Closed"),
		},
		Obligation {
			ID: String::from("Air::Auth_Health_Probe"),

			Element: String::from("Air"),

			Subject: String::from(
				"CheckAuthenticationService simulates a 50ms sleep instead of \
				 probing the service",
			),

			Detail: String::from(
				"check the authentication process/endpoint and token store \
				 instead of simulating a health check.",
			),

			Gate: String::from("cargo test -p Air"),

			Status: String::from("Closed"),
		},
		Obligation {
			ID: String::from("Rest::Rewrite_Transforms"),

			Element: String::from("Rest"),

			Subject: String::from(
				"Sky's astro.config.ts previously patched WorkbenchJS, \
				 DesktopMainJS and page HTML with inline writeFile calls",
			),

			Detail: String::from(
				"the three transforms now live in Rest Rewrite modules with \
				 markers and idempotence tests (Rewrite::Shapes::Payload, \
				 Program and Webview); Sky's astro.config.ts keeps only its \
				 InjectModulePreload page-shell step (migration landed).",
			),

			Gate: String::from("cargo test -p Rest --test Realize"),

			Status: String::from("Closed"),
		},
		Obligation {
			ID: String::from("Packaging::Layout_Authority"),

			Element: String::from("Maintain"),

			Subject: String::from(
				"Mountain's ResolveBootstrapScript walks Cocoon/Target paths \
				 and embeds prepublishOnly hints",
			),

			Detail: String::from(
				"read the bootstrap location from the declared \
				 HostEntry/Placement rows so packaging layout has one owner.",
			),

			Gate: String::from("cargo test -p Maintain"),

			Status: String::from("Open"),
		},
	]
}

use Store::Workflow::Obligation::Type as Obligation;
