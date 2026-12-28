/**
 * # Maintain/Test/VariantEmbeddedTransport.test.mjs: static checks over the
 * embedded/minimal/Sky/Static and alternate-transport (TauriChannel,
 * VinegRPC, VinegRPCWeb, ElectronIPC label) runtime wiring.
 *
 * Authored-only static check; run with
 * `node --test Element/Maintain/Test/VariantEmbeddedTransport.test.mjs`.
 * Reads source/generated text only; never builds or launches anything.
 */

import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const RepositoryRoot = path.resolve(
	path.dirname(fileURLToPath(import.meta.url)),
	"../../..",
);

const Read = (relative) =>
	readFileSync(path.join(RepositoryRoot, relative), "utf8");

const Exists = (relative) => existsSync(path.join(RepositoryRoot, relative));

const Profile = (name) => {
	const relative = `.config/land/generated/profiles/${name}.toml`;
	const text = Read(relative);
	const values = {};
	for (const line of text.split(/\r?\n/)) {
		const match = /^([A-Za-z_][A-Za-z0-9_]*)\s*=\s*"([^"]*)"\s*$/.exec(
			line.trim(),
		);
		if (match) values[match[1]] = match[2];
	}
	return { text, values };
};

const Between = (text, start, end) => {
	const from = text.indexOf(start);
	assert.ok(from >= 0, `missing start marker: ${start}`);
	const to = text.indexOf(end, from + start.length);
	assert.ok(to >= 0, `missing end marker: ${end}`);
	return text.slice(from, to);
};

test("profile composer emits the full route manifest for Wind's ResolveRoute", () => {
	const source = Read(
		"Element/Maintain/Configuration/Source/Template/Profiles/Resolve.rs",
	);
	for (const field of [
		"LandShell",
		"LandWorkbench",
		"LandTransport",
		"LandCompile",
		"LandProfile",
		"LandExtensionHost",
	]) {
		assert.match(
			source,
			new RegExp(
				`Environment\\.insert\\(\\s*String::from\\("${field}"\\)`,
			),
			`composer must insert ${field}`,
		);
	}
	assert.match(
		source,
		/Preset_Row\.Transport\.clone\(\)/,
		"LandTransport must come from the preset row",
	);
	assert.match(
		source,
		/Preset_Row\.Workbench\.clone\(\)/,
		"LandWorkbench must come from the preset row",
	);
	assert.match(
		source,
		/Preset_Row\.Shell\.clone\(\)/,
		"LandShell must come from the preset row",
	);
	assert.match(
		source,
		/Preset_Row\.Compile\.clone\(\)/,
		"LandCompile must come from the preset row",
	);
});

test("Wind resolves the transport from LandTransport and the gRPC routes select the gRPC client", () => {
	const resolver = Read(
		"Element/Wind/Source/Configuration/Route/Resolve/ResolveRoute.ts",
	);
	assert.match(
		resolver,
		/Env\["LandTransport"\]\s*\?\?/,
		"ResolveRoute must read LandTransport",
	);
	assert.match(
		resolver,
		/Env\["LandWorkbench"\]\s*\?\?/,
		"ResolveRoute must read LandWorkbench",
	);
	assert.match(
		resolver,
		/Env\["LandShell"\]\s*\?\?/,
		"ResolveRoute must read LandShell",
	);
	assert.match(
		resolver,
		/Env\["LandCompile"\]\s*!==\s*undefined/,
		"ResolveRoute must read LandCompile",
	);

	const select = Read(
		"Element/Wind/Source/Configuration/Route/Plan/SelectTransport.ts",
	);
	assert.match(
		select,
		/Route\.Transport === "VinegRPC" \|\| Route\.Transport === "VinegRPCWeb"/,
	);
	assert.match(select, /MainProcessService: "gRPCChannelClient"/);
	assert.match(
		select,
		/Route\.Transport === "TauriIPC" \|\| Route\.Transport === "TauriChannel"/,
	);
	assert.match(
		select,
		/MainProcessService: Sky\s*\?\s*"TauriMainProcessService"\s*:\s*"TauriChannelClient"/,
	);
	assert.match(select, /Route\.Transport === "ElectronIPC"/);

	const factory = Read(
		"Element/Wind/Source/Service/RendererRegistry/Function/DefaultRendererFactory.ts",
	);
	assert.match(
		factory,
		/if \(Selected === "gRPCChannelClient"\)\s*\{\s*return CreategRPCChannelClient\(\);/,
	);
});

test("gRPC renderer client is the Vine.RendererService client over native HTTP/2 or ConnectWeb", () => {
	const client = Read("Element/Wind/Source/Service/gRPCChannelClient.ts");
	assert.match(client, /Vine\.RendererService/);
	assert.match(client, /NativeH2/);
	assert.match(client, /ConnectWeb/);
	assert.match(client, /CreategRPCMountainDispatch/);
	assert.ok(
		Exists(
			"Element/Wind/Source/Service/gRPCChannelClient/Transport/CreateNativeH2Transport.ts",
		),
	);
	assert.ok(
		Exists(
			"Element/Wind/Source/Service/gRPCChannelClient/Transport/CreateConnectWebTransport.ts",
		),
	);
});

test("Wind factories resolve Rest's compiled modules at runtime instead of a hard-coded Source-relative path", () => {
	const helper = Read(
		"Element/Wind/Source/Function/Rest/ResolveRestModuleBase.ts",
	);
	assert.match(helper, /__LAND_REST_BASE__/);
	assert.match(helper, /\/Static\/Application\/vs\/base/);
	assert.match(helper, /Rest\/Target\/Microsoft\/VSCode\/out\/vs\/base/);
	assert.match(helper, /import\.meta\.url/);

	for (const relative of [
		"Element/Wind/Source/Service/TauriChannelClient/Function/CreateTauriChannelClient.ts",
		"Element/Wind/Source/Service/ServerWebSocketClient/Function/CreateServerWebSocketClient.ts",
		"Element/Wind/Source/Service/TauriMainProcessService/Service/TauriChannel.ts",
	]) {
		const source = Read(relative);
		assert.match(
			source,
			/ResolveRestModuleBase/,
			`${relative} must use ResolveRestModuleBase`,
		);
		assert.doesNotMatch(
			source,
			/const RestOut\s*=\s*\n?\s*"\.\.\/\.\.\/\.\.\/\.\.\/Rest\/Target/,
			`${relative} must not keep the hard-coded RestOut`,
		);
	}

	const channelClient = Read(
		"Element/Wind/Source/Service/TauriChannelClient/Function/CreateTauriChannelClient.ts",
	);
	assert.match(
		channelClient,
		/TauriChannelClient unavailable: Rest compiled base modules could not be loaded/,
	);
	assert.match(channelClient, /parts\/ipc\/common\/ipc\.js/);
	const options = Read(
		"Element/Wind/Source/Service/TauriChannelClient/Type/TauriChannelOptions.ts",
	);
	assert.match(options, /readonly RestBase\?: string \| undefined;/);
});

test("Sky maps gRPC routes to its gRPC bridge and Tauri routes to the Tauri invoke bridge", () => {
	const kind = Read(
		"Element/Sky/Source/Function/Sky/Bridge/Function/RendererBridgeKind.ts",
	);
	assert.match(
		kind,
		/if \(Selection\.MainProcessService === "gRPCChannelClient"\)\s*\{\s*return "gRPCBridge";/,
	);
	assert.match(
		kind,
		/Selection\.MainProcessService === "TauriChannelClient"/,
	);
	assert.match(kind, /return "TauriBridge"/);
	assert.match(kind, /return "BrowserBridge"/);

	const grpc = Read(
		"Element/Sky/Source/Function/Sky/Bridge/Function/CreategRPCBridge.ts",
	);
	assert.match(
		grpc,
		/@codeeditorland\/wind\/Target\/Service\/gRPCChannelClient\.js/,
	);
	assert.match(grpc, /__LAND_GRPC_ENDPOINT__/);
	assert.match(grpc, /__LAND_GRPC_TOKEN__/);

	const windowBuild = Read(
		"Element/Mountain/Configuration/Source/Binary/Build/Builder/WindowBuild/WindowBuild.rs",
	);
	assert.match(windowBuild, /__LAND_GRPC_ENDPOINT_VALUE__/);
	assert.match(windowBuild, /__LAND_GRPC_TOKEN_VALUE__/);
	assert.match(windowBuild, /__LAND_GRPC_SHELL_VALUE__/);
	assert.match(
		windowBuild,
		/VinegRPC\s*\|\s*crate::Route::Dimension::Transport::Enum::Enum::VinegRPCWeb/,
	);
});

test("Mountain predicates route the Vine transports, TauriChannel and the embedded/static/minimal families", () => {
	const predicate = (name) =>
		Read(
			`Element/Mountain/Configuration/Source/Route/Branch/Predicate/${name}.rs`,
		);
	assert.match(
		predicate("Uses_gRPC_Renderer"),
		/Transport::Enum::Enum::VinegRPC \| Transport::Enum::Enum::VinegRPCWeb/,
	);
	assert.match(
		predicate("Uses_Vine_Server"),
		/Spawns_Cocoon::Fn\(Route\) \|\| super::Uses_gRPC_Renderer::Fn\(Route\)/,
	);
	assert.match(
		predicate("Uses_Channel_Server"),
		/Transport::Enum::Enum::TauriChannel \| Transport::Enum::Enum::TauriIPC/,
	);
	assert.match(
		predicate("Uses_Channel_Server"),
		/Route\.Workbench != Workbench::Enum::Enum::Sky/,
	);
	assert.match(
		predicate("Spawns_Cocoon"),
		/ExtensionHost::Enum::Enum::CocoonNode\s*\|\s*ExtensionHost::Enum::Enum::CocoonInProcess/,
	);
	assert.match(
		predicate("Embedded_Branch"),
		/Route\.Workbench == Workbench::Enum::Enum::Embedded/,
	);
	assert.match(
		predicate("Extension_Host_Available"),
		/!matches!\(Route\.ExtensionHost, ExtensionHost::Enum::Enum::GroveWASM\)/,
	);

	const runtimePath = Read(
		"Element/Mountain/Configuration/Source/Route/Branch/Path/Runtime_Path.rs",
	);
	assert.match(runtimePath, /return "embedded-window";/);
	assert.match(runtimePath, /return "static-window";/);
	assert.match(runtimePath, /return "ipc-window";/);
	assert.match(
		runtimePath,
		/Transport::Enum::Enum::VinegRPC \| Transport::Enum::Enum::VinegRPCWeb/,
	);
	assert.match(runtimePath, /return "window";/);

	const setup = Read(
		"Element/Mountain/Configuration/Source/Binary/Main/Entry/Setup.rs",
	);
	assert.match(
		setup,
		/if crate::Route::Branch::Predicate::Uses_Channel_Server::Fn\(&Route\)/,
	);
	assert.match(
		setup,
		/crate::IPC::ChannelServer::Contract::NewState::Fn\(\)/,
	);
	assert.match(setup, /ChannelServer is not/);
	assert.match(setup, /RouteIPC feature off/);

	const postSetup = Read(
		"Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/PostSetup.rs",
	);
	assert.match(postSetup, /if Uses_Vine_Server\s*\{/);
	assert.match(postSetup, /VineStartFn\(/);
	assert.match(
		postSetup,
		/if !crate::Route::Branch::Predicate::Spawns_Cocoon::Fn\(&PostSetupRoute\)/,
	);
});

test("Mountain preset table carries the declared transports for the variant families", () => {
	const presets = Read(
		"Element/Mountain/Configuration/Source/Route/Table/Presets.rs",
	).replace(/\s+/g, " ");
	const row = (name) => {
		const match = new RegExp(
			`\\(\\s*"${name}",\\s*"([^"]+)",\\s*"([^"]+)",\\s*"([^"]+)",\\s*"([^"]+)",\\s*"([^"]+)",?\\s*\\)`,
		).exec(presets);
		assert.ok(match, `preset ${name} missing`);
		return {
			Compile: match[5],
			ExtensionHost: match[3],
			Shell: match[1],
			Transport: match[4],
			Workbench: match[2],
		};
	};
	assert.deepEqual(row("IPC"), {
		Compile: "IPC",
		ExtensionHost: "CocoonNode",
		Shell: "Tauri",
		Transport: "TauriChannel",
		Workbench: "Bundled",
	});
	assert.deepEqual(row("Sky"), {
		Compile: "Static,ExtensionHost",
		ExtensionHost: "CocoonNode",
		Shell: "Tauri",
		Transport: "TauriIPC",
		Workbench: "Sky",
	});
	assert.deepEqual(row("Static"), {
		Compile: "Static",
		ExtensionHost: "None",
		Shell: "Tauri",
		Transport: "TauriIPC",
		Workbench: "Static",
	});
	assert.deepEqual(row("Embedded"), {
		Compile: "Static,ExtensionHost",
		ExtensionHost: "CocoonNode",
		Shell: "Tauri",
		Transport: "TauriIPC",
		Workbench: "Embedded",
	});
	assert.deepEqual(row("Minimal"), {
		Compile: "Static",
		ExtensionHost: "None",
		Shell: "Tauri",
		Transport: "TauriIPC",
		Workbench: "Embedded",
	});
	assert.equal(row("VinegRPC").Transport, "VinegRPC");
	assert.equal(row("VinegRPCWeb").Transport, "VinegRPCWeb");
	assert.equal(row("SkyVinegRPCWeb").Transport, "VinegRPCWeb");
	assert.equal(row("BundledVinegRPCWeb").Transport, "VinegRPCWeb");
	assert.equal(row("WorkerVinegRPCWeb").Transport, "VinegRPCWeb");
	assert.equal(row("Electron").Transport, "ElectronIPC");
});

test("generated profiles declare honest extension hosts for embedded, minimal, static and Sky", () => {
	const expectations = [
		["debug-embedded", "CocoonNode", "Embedded"],
		["production-embedded", "CocoonNode", "Embedded"],
		["release-embedded", "CocoonNode", "Embedded"],
		["debug-minimal", "None", "Minimal"],
		["production-minimal", "None", "Minimal"],
		["release-minimal", "None", "Minimal"],
		["debug-static", "None", "Static"],
		["production-static", "None", "Static"],
		["debug-sky", "CocoonNode", "Sky"],
		["production-sky", "CocoonNode", "Sky"],
		["debug-ipc", "CocoonNode", "IPC"],
		["production-ipc", "CocoonNode", "IPC"],
		["debug-vine-grpc", "CocoonNode", "VinegRPC"],
		["debug-vine-grpc-web", "CocoonNode", "VinegRPCWeb"],
		["production-vine-grpc", "CocoonNode", "VinegRPC"],
		["production-vine-grpc-web", "CocoonNode", "VinegRPCWeb"],
		["debug-electron", "ServerNode", "Electron"],
		["debug-electron-bundled", "ServerNode", "Electron"],
	];
	for (const [name, extensionHost, workbench] of expectations) {
		const relative = `.config/land/generated/profiles/${name}.toml`;
		if (!Exists(relative)) continue;
		const { values } = Profile(name);
		assert.equal(
			values.LandExtensionHost,
			extensionHost,
			`${name}: LandExtensionHost`,
		);
		assert.equal(
			values.LandBundleRoute,
			workbench,
			`${name}: LandBundleRoute`,
		);
	}
	const minimal = Profile("debug-minimal").values;
	assert.equal(
		minimal.Compile,
		"false",
		"minimal debug is not compiled as a release",
	);
	const embedded = Profile("production-embedded").values;
	assert.equal(
		embedded.LandBundleMode,
		"bundled",
		"production embedded uses the bundled workbench",
	);
});

test("ElectronIPC label is gated honestly as unsupported at runtime, not claimed as an Electron host", () => {
	const window = Read(
		"Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Window.rs",
	);
	assert.doesNotMatch(window, /Electron host owns the renderer/);
	assert.match(window, /legacy Electron-compat label: no Electron runtime/);
	assert.match(window, /unsupported at/);

	const postSetup = Read(
		"Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/PostSetup.rs",
	);
	assert.match(
		postSetup,
		/Shell=Electron is a legacy Electron-compat label: no Electron runtime is launched, no window is opened and no ElectronIPC renderer transport is constructed/,
	);

	const manual = Read(
		"Element/Maintain/Configuration/Source/Manual/Render.rs",
	);
	assert.match(manual, /Mountain opens no window for `Shell=Electron`/);
	assert.match(manual, /unsupported at runtime/);
	assert.doesNotMatch(
		manual,
		/renderer-to-backend traffic uses Tauri events through the Electron-shaped shim/,
	);

	const opensWindow = Read(
		"Element/Mountain/Configuration/Source/Route/Branch/Predicate/Opens_Window.rs",
	);
	const opensWindowBody = Between(opensWindow, "pub fn Fn", "use crate");
	assert.match(opensWindowBody, /Route\.Shell == Shell::Enum::Enum::Tauri/);
	assert.doesNotMatch(opensWindowBody, /Electron/);
});
