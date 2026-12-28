/**
 * # Maintain/Test/WorkerGroveRuntime.test.mjs: static reachability and honesty
 * checks for the WebWorker and GroveWASM extension-host families.
 *
 * Authored-only static check; run with
 * `node --test Element/Maintain/Test/WorkerGroveRuntime.test.mjs`.
 * Reads source, generated profiles and (when already staged) compiled/staged
 * Rest trees. Never builds or launches anything; artifact checks skip cleanly
 * when the corresponding tree has not been staged yet.
 */

import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const RepositoryRoot = path.resolve(
	path.dirname(fileURLToPath(import.meta.url)),
	"../../..",
);

const Read = (Relative) =>
	readFileSync(path.join(RepositoryRoot, Relative), "utf8");

const Exists = (Relative) => existsSync(path.join(RepositoryRoot, Relative));

const ParseProfile = (Name) => {
	const Text = Read(`.config/land/generated/profiles/${Name}.toml`);
	const Values = {};
	for (const Line of Text.split(/\r?\n/)) {
		const Match = /^([A-Za-z_][A-Za-z0-9_]*)\s*=\s*"([^"]*)"\s*$/.exec(
			Line.trim(),
		);
		if (Match) Values[Match[1]] = Match[2];
	}
	return { Text, Values };
};

const GeneratedProfileNames = () =>
	readdirSync(path.join(RepositoryRoot, ".config/land/generated/profiles"))
		.filter((Name) => Name.endsWith(".toml"))
		.map((Name) => Name.slice(0, -".toml".length))
		.sort();

const WEBWORKER_PROFILES = [
	"debug-browser-bundled",
	"debug-browser-bundled-reactor",
	"debug-worker",
	"debug-worker-reactor",
	"production-worker",
	"production-worker-reactor",
];

const GROVEWASM_PROFILES = [
	"debug-grove",
	"debug-grove-reactor",
	"debug-grove-web",
	"debug-grove-web-reactor",
	"production-grove",
	"production-grove-reactor",
	"production-grove-web",
	"production-grove-web-reactor",
];

const GROVE_HOST_NOTE =
	"# Extension host: GroveWASM (experimental/unavailable: no runnable Grove host is launched; extensions disabled)";

test("generated WebWorker profiles declare their host and carry no Grove note", () => {
	const Profiles = GeneratedProfileNames().map((Name) => ({
		Name,
		...ParseProfile(Name),
	}));
	const WebWorker = Profiles.filter(
		({ Values }) => Values.LandExtensionHost === "WebWorker",
	);
	assert.deepEqual(
		WebWorker.map(({ Name }) => Name).sort(),
		WEBWORKER_PROFILES,
		"the generated WebWorker profile set is pinned",
	);
	for (const { Name, Text, Values } of WebWorker) {
		assert.equal(Values.Product, "Static", `${Name}: Product`);
		assert.equal(
			Values.TierExtensionHost,
			"Process",
			`${Name}: TierExtensionHost`,
		);
		assert.doesNotMatch(
			Text,
			/experimental\/unavailable/,
			`${Name}: WebWorker must not be marked unavailable`,
		);
		assert.doesNotMatch(
			Values.CargoFeatures ?? "",
			/(?:^|,)grove(?:,|$)/,
			`${Name}: no Cargo grove feature`,
		);
		if (Values.LandPreset === "WorkerBrowser") {
			assert.equal(
				Values.LandBundleVariant,
				"browser",
				`${Name}: bundle variant`,
			);
			assert.equal(
				Values.LandBundleMode,
				"bundled",
				`${Name}: bundle mode`,
			);
			assert.equal(Values.Variant, "Bundled/Browser", `${Name}: variant`);
		} else {
			assert.equal(Values.LandPreset, "Worker", `${Name}: preset`);
			assert.equal(
				Values.LandBundleVariant,
				"electron",
				`${Name}: bundle variant`,
			);
			assert.equal(Values.Variant, "Mountain", `${Name}: variant`);
		}
	}
});

test("generated GroveWASM profiles stay explicitly experimental/unavailable", () => {
	const Profiles = GeneratedProfileNames().map((Name) => ({
		Name,
		...ParseProfile(Name),
	}));
	const Grove = Profiles.filter(
		({ Values }) => Values.LandExtensionHost === "GroveWASM",
	);
	assert.deepEqual(
		Grove.map(({ Name }) => Name).sort(),
		GROVEWASM_PROFILES,
		"the generated GroveWASM profile set is pinned",
	);
	for (const { Name, Text, Values } of Grove) {
		assert.equal(Values.Product, "Static", `${Name}: Product`);
		assert.match(
			Text,
			new RegExp(
				`^${GROVE_HOST_NOTE.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}$`,
				"m",
			),
			`${Name}: honest header`,
		);
		assert.ok(
			Values.LandPreset === "Grove" || Values.LandPreset === "GroveWeb",
			`${Name}: Grove preset`,
		);
		assert.doesNotMatch(
			Values.CargoFeatures ?? "",
			/(?:^|,)grove(?:,|$)/,
			`${Name}: no Cargo grove feature is enabled`,
		);
	}
	for (const { Name, Values } of Profiles) {
		assert.doesNotMatch(
			Values.CargoFeatures ?? "",
			/(?:^|,)grove(?:,|$)/,
			`${Name}: no generated profile enables the empty Cargo grove feature`,
		);
	}
});

test("Mountain marks only GroveWASM unavailable and keeps WebWorker on worker-window", () => {
	const Predicate = Read(
		"Element/Mountain/Configuration/Source/Route/Branch/Predicate/Extension_Host_Available.rs",
	);
	assert.match(
		Predicate,
		/!matches!\(\s*Route\.ExtensionHost,\s*ExtensionHost::Enum::Enum::GroveWASM\s*\)/,
		"Extension_Host_Available is false only for GroveWASM",
	);
	const PostSetup = Read(
		"Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/PostSetup.rs",
	);
	assert.match(
		PostSetup,
		/Extension_Host_Available::Fn/,
		"PostSetup consults the predicate",
	);
	assert.match(
		PostSetup,
		/Fallback::Observe\(\s*"grove"/,
		"PostSetup records the grove fallback",
	);
	assert.match(
		PostSetup,
		/ExtensionHost=GroveWASM is experimental\/unavailable: no runnable Grove host is launched/,
		"PostSetup warns explicitly for GroveWASM",
	);
	const Report = Read(
		"Element/Mountain/Configuration/Source/FeatureAvailability/Report.rs",
	);
	assert.match(
		Report,
		/if Profile\.ExtensionHost == "GroveWASM"/,
		"FeatureAvailability reports GroveWASM",
	);
	assert.match(
		Report,
		/Fallback::Notice[\s\S]{0,400}"grove"/,
		"FeatureAvailability emits a grove fallback notice",
	);
	const RuntimePath = Read(
		"Element/Mountain/Configuration/Source/Route/Branch/Path/Runtime_Path.rs",
	);
	assert.match(
		RuntimePath,
		/Route\.ExtensionHost == ExtensionHost::Enum::Enum::WebWorker[\s\S]{0,120}return "worker-window"/,
		"WebWorker keeps the worker-window runtime path",
	);
	const SpawnsCocoon = Read(
		"Element/Mountain/Configuration/Source/Route/Branch/Predicate/Spawns_Cocoon.rs",
	);
	const SpawnMatch =
		/matches!\(\s*Route\.ExtensionHost,([\s\S]*?)\)\s*\}/.exec(
			SpawnsCocoon,
		);
	assert.ok(SpawnMatch, "Spawns_Cocoon match arms found");
	assert.match(
		SpawnMatch[1],
		/CocoonNode/,
		"Spawns_Cocoon covers CocoonNode",
	);
	assert.match(
		SpawnMatch[1],
		/CocoonInProcess/,
		"Spawns_Cocoon covers CocoonInProcess",
	);
	assert.doesNotMatch(
		SpawnMatch[1],
		/WebWorker|GroveWASM/,
		"Spawns_Cocoon never spawns for WebWorker or GroveWASM",
	);
	const Cargo = Read("Element/Mountain/Cargo.toml");
	assert.match(
		Cargo,
		/^grove\s*=\s*\[\]\s*$/m,
		"Mountain grove feature stays empty",
	);
	assert.doesNotMatch(
		Cargo,
		/\bGrove\s*=\s*\{/,
		"Mountain has no Grove crate dependency/spawn path",
	);
	assert.ok(
		Exists(
			"Element/Mountain/Test/Route/Branches/GroveWASM_Extension_Host_Is_Unavailable.rs",
		),
		"Mountain route test for the honest GroveWASM status exists",
	);
});

test("Grove crate has a gRPC host adapter but no built binary or Mountain launch path", () => {
	const Service = Read(
		"Element/Grove/Configuration/Source/Host/Server/Methods/Service.rs",
	);
	assert.match(
		Service,
		/impl GroveService for HostService/,
		"the generated GroveService server trait is implemented",
	);
	for (const Method of [
		"load_extension",
		"unload_extension",
		"activate_extension",
		"deactivate_extension",
		"get_extension_status",
		"list_extensions",
		"extension_api_call",
		"get_configuration",
		"update_configuration",
		"load_wasm_module",
		"unload_wasm_module",
		"health_check",
	]) {
		assert.match(
			Service,
			new RegExp(`async fn ${Method}\\(`),
			`GroveService.${Method} is implemented`,
		);
	}
	const Events = Read(
		"Element/Grove/Configuration/Source/Host/Server/Methods/Events.rs",
	);
	assert.match(
		Events,
		/impl GroveEventStream for HostService/,
		"the generated GroveEventStream server trait is implemented",
	);
	const Serve = Read(
		"Element/Grove/Configuration/Source/Host/Server/Methods/Serve.rs",
	);
	assert.match(
		Serve,
		/GroveServiceServer::new\(HostService::new/,
		"Serve registers GroveService",
	);
	assert.match(
		Serve,
		/GroveEventStreamServer::new\(HostService::new/,
		"Serve registers GroveEventStream",
	);
	assert.match(
		Serve,
		/server\.host\.shutdown\(\)\.await/,
		"Serve shuts the host down after the server stops",
	);
	// The adapter is only source: no built Grove binary is staged, Mountain
	// has no Grove dependency/client/spawn path and no profile enables the
	// Cargo `grove` feature, so the experimental/unavailable status stays.
	assert.equal(
		existsSync(path.join(RepositoryRoot, "Element/Grove/Target")),
		false,
		"no built Grove binary target exists",
	);
	for (const Binary of [
		"Target/debug/Grove.exe",
		"Target/release/Grove.exe",
	]) {
		assert.equal(
			existsSync(path.join(RepositoryRoot, Binary)),
			false,
			`no staged ${Binary}`,
		);
	}
	assert.doesNotMatch(
		Read("Element/Mountain/Cargo.toml"),
		/\bGrove\s*=\s*\{/,
		"Mountain has no Grove crate dependency",
	);
	assert.match(
		Read(
			"Element/Mountain/Configuration/Source/Route/Branch/Predicate/Extension_Host_Available.rs",
		),
		/!matches!\(\s*Route\.ExtensionHost,\s*ExtensionHost::Enum::Enum::GroveWASM\s*\)/,
		"Mountain keeps GroveWASM unavailable until it launches the host",
	);
});

test("Maintain never claims a runnable Grove host and emits the preset host", () => {
	const Registry = Read(
		"Element/Maintain/Configuration/Source/FeatureCore/Registry.rs",
	);
	assert.match(
		Registry,
		/"Grove WASM extension-host tier gate \(experimental\/unavailable: declared only; no runnable Grove host is launched\)"/,
		"grove registry summary is honest",
	);
	assert.match(
		Registry,
		/"Unavailable: no runnable Grove host is launched; the Grove crate has a gRPC host server adapter \(Grove Host\) but no compiled host binary, no extension-host protocol client and Mountain has no Grove spawn path"/,
		"grove non-reactor implementation text is honest",
	);
	assert.match(
		Registry,
		/"Unavailable: the same Grove WASM host gap under ReactorBackend"/,
		"grove reactor implementation text is honest",
	);
	const Manual = Read(
		"Element/Maintain/Configuration/Source/Manual/Render.rs",
	);
	assert.match(
		Manual,
		/"GroveWASM" => String::from\(\s*"No runnable Grove host is launched: GroveWASM profiles are experimental\/unavailable and extensions are disabled\."/,
		"manual GroveWASM description is honest",
	);
	assert.doesNotMatch(
		Manual,
		/Extensions run in the Grove WASM host/,
		"no stale runnable-Grove claim remains in the manual",
	);
	const Resolve = Read(
		"Element/Maintain/Configuration/Source/Template/Profiles/Resolve.rs",
	);
	assert.match(
		Resolve,
		/Environment\.insert\(\s*String::from\("LandExtensionHost"\),\s*Preset_Row\.ExtensionHost\.clone\(\),\s*\)/,
		"profile composer emits the preset's extension host",
	);
	const RenderProfile = Read(
		"Element/Maintain/Configuration/Source/Template/Profiles/Render/Profile.rs",
	);
	assert.ok(
		RenderProfile.includes(GROVE_HOST_NOTE.replace(/^# /, "").trim()),
		"GroveWASM profiles render the honest header",
	);
	assert.ok(
		Exists("Element/Maintain/Configuration/Source/FeatureCore/Tests.rs") &&
			Read(
				"Element/Maintain/Configuration/Source/FeatureCore/Tests.rs",
			).includes("fn Grove_Row_Reports_Experimental_Unavailable_Host()"),
		"registry honesty test exists",
	);
});

test("Cocoon refuses GroveWASM and its browser worker host transfers ArrayBuffers", () => {
	const Hosting = Read(
		"Element/Cocoon/Source/Configuration/Variants/Value/HostingVariants.ts",
	);
	const WasmStart = Hosting.indexOf("WASM: {");
	const WebWorkerStart = Hosting.indexOf("WebWorker: {", WasmStart);
	assert.ok(
		WasmStart >= 0 && WebWorkerStart > WasmStart,
		"hosting rows found",
	);
	const WasmRow = Hosting.slice(WasmStart, WebWorkerStart);
	assert.match(WasmRow, /Entry: "None"/, "WASM row entry is None");
	assert.match(
		WasmRow,
		/ExtensionHost: \["GroveWASM"\]/,
		"WASM row maps GroveWASM",
	);
	assert.match(
		WasmRow,
		/Mode: "Unsupported"/,
		"WASM row mode is Unsupported",
	);
	assert.match(WasmRow, /Supported: false/, "WASM row is not supported");
	assert.match(
		WasmRow,
		/Cocoon:Hosting:WASM:Unsupported/,
		"WASM row refuses explicitly",
	);
	const WebWorkerRow = Hosting.slice(WebWorkerStart, WebWorkerStart + 1400);
	assert.match(
		WebWorkerRow,
		/Mode: "Worker"/,
		"WebWorker row mode is Worker",
	);
	assert.match(WebWorkerRow, /Supported: true/, "WebWorker row is supported");
	assert.match(
		Read(
			"Element/Cocoon/Source/Configuration/Variants/Function/HostingFor.ts",
		),
		/case "GroveWASM":[\s\S]{0,120}HostingVariants\["WASM"\]/,
		"HostingFor maps GroveWASM to WASM",
	);
	for (const Entry of [
		"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Entry/WorkerEntry.ts",
		"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Entry/BrowserWorkerEntry.ts",
		"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Stdio/Entry/StdioChildEntry.ts",
		"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Function/ResolveWorkerEntry.ts",
		"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Function/RunBrowserWorker.ts",
	]) {
		assert.ok(Exists(Entry), `${Entry} exists`);
	}
	const RunBrowserWorker = Read(
		"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Function/RunBrowserWorker.ts",
	);
	assert.match(
		RunBrowserWorker,
		/new Uint8Array\(Bytes\.byteLength\)/,
		"RunBrowserWorker copies outgoing bytes into a plain ArrayBuffer",
	);
	assert.match(
		RunBrowserWorker,
		/Channel\.postMessage\(Data, \[Data\]\)/,
		"RunBrowserWorker transfers the ArrayBuffer",
	);
	const ResolveWorker = Read(
		"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Function/ResolveWorkerEntry.ts",
	);
	assert.match(
		ResolveWorker,
		/vs\/workbench\/api\/worker\/extensionHostWorker\.js/,
		"ResolveWorkerEntry prefers the upstream browser worker",
	);
	assert.match(
		ResolveWorker,
		/vs\/workbench\/api\/node\/extensionHostProcess\.js/,
		"ResolveWorkerEntry falls back to the Node host",
	);
	const VariantsTest = Read("Element/Cocoon/Test/Variants.test.ts");
	assert.match(
		VariantsTest,
		/not-array-buffer/,
		"browser worker regression test rejects non-ArrayBuffer transfers",
	);
});

const WorkerClosure = (VsRoot) => {
	const Queue = [
		"workbench/api/worker/extensionHostWorkerMain.js",
		"workbench/api/worker/extensionHostWorker.js",
	];
	const Seen = new Set();
	const Missing = [];
	let Imports = 0;
	while (Queue.length > 0 && Seen.size < 400) {
		const Relative = Queue.shift();
		if (Seen.has(Relative)) continue;
		Seen.add(Relative);
		const File = path.join(VsRoot, ...Relative.split("/"));
		if (!existsSync(File)) {
			Missing.push(Relative);
			continue;
		}
		const Text = readFileSync(File, "utf8");
		const Pattern =
			/(?:from\s+|import\s*\(\s*|import\s+)["'](\.[^"']+)["']/g;
		let Match;
		while ((Match = Pattern.exec(Text)) !== null) {
			Imports += 1;
			const Specifier = Match[1].split("?")[0].split("#")[0];
			const Target = path.posix.normalize(
				path.posix.join(path.posix.dirname(Relative), Specifier),
			);
			if (!Seen.has(Target)) Queue.push(Target);
		}
	}
	return { Files: Seen.size, Imports, Missing };
};

const WORKER_DESCRIPTOR_FILES = [
	"editor/browser/services/editorWorkerService.js",
	"platform/profiling/electron-browser/profileAnalysisWorkerService.js",
	"workbench/contrib/mediaPreview/browser/imageViewer.js",
	"workbench/contrib/notebook/browser/services/notebookWorkerServiceImpl.js",
	"workbench/services/extensions/browser/webWorkerExtensionHost.js",
	"workbench/services/languageDetection/browser/languageDetectionWorkerServiceImpl.js",
	"workbench/services/textMate/browser/backgroundTokenization/threadedBackgroundTokenizerFactory.js",
];

const WORKER_MAIN_URL =
	"/Static/Application/vs/workbench/api/worker/extensionHostWorkerMain.js";
const WORKER_IFRAME_URL =
	"/Static/Application/vs/workbench/services/extensions/worker/webWorkerExtensionHostIframe.html";

test("compiled and staged Static/Application trees carry a complete rewritten worker closure", (Context) => {
	const Roots = [
		"Element/Rest/Target/Microsoft/VSCode/out/vs",
		"Element/Mountain/Target/frontend/Static/Application/vs",
	];
	let Checked = 0;
	for (const RelativeRoot of Roots) {
		if (!Exists(RelativeRoot)) {
			Context.diagnostic(`${RelativeRoot}: not staged, skipped`);
			continue;
		}
		Checked += 1;
		const VsRoot = path.join(RepositoryRoot, RelativeRoot);
		const Closure = WorkerClosure(VsRoot);
		assert.deepEqual(
			Closure.Missing,
			[],
			`${RelativeRoot}: worker closure imports resolve`,
		);
		assert.ok(
			Closure.Files >= 8,
			`${RelativeRoot}: worker closure file count`,
		);
		assert.ok(
			Closure.Imports >= 50,
			`${RelativeRoot}: worker closure import count`,
		);
		const Host = readFileSync(
			path.join(
				VsRoot,
				"workbench/services/extensions/browser/webWorkerExtensionHost.js",
			),
			"utf8",
		);
		assert.ok(
			Host.includes("__LAND_WORKER_URLS_REWRITTEN__"),
			`${RelativeRoot}: worker URL rewrite marker`,
		);
		assert.ok(
			Host.includes(WORKER_MAIN_URL),
			`${RelativeRoot}: worker main URL`,
		);
		assert.ok(
			Host.includes(WORKER_IFRAME_URL),
			`${RelativeRoot}: worker iframe URL`,
		);
		for (const Descriptor of WORKER_DESCRIPTOR_FILES) {
			const File = path.join(VsRoot, ...Descriptor.split("/"));
			assert.ok(
				existsSync(File),
				`${RelativeRoot}: ${Descriptor} exists`,
			);
			const Text = readFileSync(File, "utf8");
			assert.ok(
				Text.includes("__LAND_WORKER_URLS_REWRITTEN__"),
				`${RelativeRoot}: ${Descriptor} carries the rewrite marker`,
			);
			assert.match(
				Text,
				/\/Static\/Application\/vs\//,
				`${RelativeRoot}: ${Descriptor} points at the complete tree`,
			);
			assert.doesNotMatch(
				Text,
				/FileAccess\.asBrowserUri\(\s*["'`]vs\/[^"'`]*WorkerMain\.js/,
				`${RelativeRoot}: ${Descriptor} has no raw worker descriptor left`,
			);
		}
		assert.ok(
			existsSync(
				path.join(
					VsRoot,
					"workbench/services/extensions/worker/webWorkerExtensionHostIframe.html",
				),
			),
			`${RelativeRoot}: worker iframe exists`,
		);
	}
	if (Checked === 0)
		Context.diagnostic("no compiled/staged Static tree present; skipped");
});

test("bundled workbench chunks resolve workers through the rewritten Static/Application URLs", (Context) => {
	const Bundles = [
		"Element/Rest/Target/Bundle",
		"Element/Mountain/Target/frontend/RestBundle",
	];
	let Checked = 0;
	for (const RelativeRoot of Bundles) {
		if (!Exists(RelativeRoot)) {
			Context.diagnostic(`${RelativeRoot}: not staged, skipped`);
			continue;
		}
		const AbsoluteRoot = path.join(RepositoryRoot, RelativeRoot);
		const Variants = RelativeRoot.endsWith("/Bundle")
			? readdirSync(AbsoluteRoot)
					.map((Name) => path.join(AbsoluteRoot, Name, "electron"))
					.filter((Directory) => existsSync(Directory))
			: [path.join(AbsoluteRoot, "electron")].filter((Directory) =>
					existsSync(Directory),
				);
		for (const Directory of Variants) {
			const Chunks = readdirSync(Directory).filter(
				(Name) => Name.endsWith(".js") && !Name.startsWith("nls."),
			);
			let WorkerUrls = 0;
			let IframeUrls = 0;
			let RawDescriptors = 0;
			for (const Chunk of Chunks) {
				const Text = readFileSync(path.join(Directory, Chunk), "utf8");
				WorkerUrls += Text.split(WORKER_MAIN_URL).length - 1;
				IframeUrls += Text.split(WORKER_IFRAME_URL).length - 1;
				RawDescriptors += (
					Text.match(
						/FileAccess\.asBrowserUri\(\s*["'`]vs\/workbench\/api\/worker\/extensionHostWorkerMain\.js/gi,
					) ?? []
				).length;
			}
			assert.ok(
				WorkerUrls >= 1,
				`${Directory}: bundled worker main URL present`,
			);
			assert.ok(
				IframeUrls >= 1,
				`${Directory}: bundled worker iframe URL present`,
			);
			assert.equal(
				RawDescriptors,
				0,
				`${Directory}: no raw worker descriptor remains`,
			);
			Checked += 1;
		}
	}
	if (Checked === 0) Context.diagnostic("no electron bundle staged; skipped");
});

test("browser host smoke pins the worker closure and rewrite checks", () => {
	const Smoke = Read("Element/Maintain/Test/BrowserHostSmoke.mjs");
	for (const Token of [
		"worker-main",
		"worker-closure",
		"worker-iframe",
		"worker-descriptor-rewrite",
	]) {
		assert.ok(
			Smoke.includes(Token),
			`BrowserHostSmoke.mjs includes ${Token}`,
		);
	}
	const Serve = Read(
		"Element/Maintain/Configuration/Source/Serve/MapPath.rs",
	);
	assert.match(
		Serve,
		/Static\/Application\//,
		"static browser host maps the compiled worker tree",
	);
	assert.match(
		Serve,
		/out\/\{Rest\}/,
		"static browser host maps the compiled worker tree under out/",
	);
});
