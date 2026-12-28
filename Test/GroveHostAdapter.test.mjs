/**
 * # Maintain/Test/GroveHostAdapter.test.mjs: static wiring checks for the
 * Grove gRPC host adapter (`Grove Host`) added under Element/Grove.
 *
 * Authored-only static check; run with
 * `node --test Element/Maintain/Test/GroveHostAdapter.test.mjs`.
 * Reads source only. Never builds, launches or dials anything.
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

const Read = (Relative) =>
	readFileSync(path.join(RepositoryRoot, Relative), "utf8");

const Exists = (Relative) => existsSync(path.join(RepositoryRoot, Relative));

const GROVE_SOURCE = "Element/Grove/Configuration/Source";

const GroveRead = (Relative) => Read(`${GROVE_SOURCE}/${Relative}`);

const SERVER_FILES = [
	"Host/Server.rs",
	"Host/Server/Methods.rs",
	"Host/Server/Methods/Construction.rs",
	"Host/Server/Methods/Mapping.rs",
	"Host/Server/Methods/Loading.rs",
	"Host/Server/Methods/API.rs",
	"Host/Server/Methods/WASM.rs",
	"Host/Server/Methods/Events.rs",
	"Host/Server/Methods/Service.rs",
	"Host/Server/Methods/Serve.rs",
	"Host/Server/Test.rs",
	"CLI/Run/Modes/RunHost.rs",
];

const RPC_METHODS = [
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
];

test("Grove gRPC host adapter source files exist and are gated on grpc + wasm", () => {
	for (const Relative of SERVER_FILES) {
		assert.ok(Exists(`${GROVE_SOURCE}/${Relative}`), `${Relative} exists`);
	}
	const Host = GroveRead("Host.rs");
	assert.match(
		Host,
		/#\[cfg\(all\(feature = "grpc", feature = "wasm", not\(target_arch = "wasm32"\)\)\)\]\s*pub mod Server;/,
		"Host declares the Server adapter behind grpc + wasm + non-wasm32",
	);
	const Server = GroveRead("Host/Server.rs");
	assert.match(Server, /pub struct Struct \{/, "adapter state struct");
	assert.match(Server, /pub struct HostService \{/, "tonic service value");
	assert.match(Server, /pub mod Methods;/, "adapter methods module");
	assert.match(
		Server,
		/#\[cfg\(test\)\]\s*mod Test;/,
		"adapter pure-conversion unit tests are declared",
	);
	const Methods = GroveRead("Host/Server/Methods.rs");
	for (const Module of [
		"API",
		"Construction",
		"Events",
		"Loading",
		"Mapping",
		"Serve",
		"Service",
		"WASM",
	]) {
		assert.match(
			Methods,
			new RegExp(`pub mod ${Module};`),
			`Methods declares ${Module}`,
		);
	}
});

test("GroveService implements every proto RPC over real host operations", () => {
	const Service = GroveRead("Host/Server/Methods/Service.rs");
	assert.match(
		Service,
		/#\[tonic::async_trait\]\s*impl GroveService for HostService/,
		"tonic async_trait impl of the generated GroveService trait",
	);
	for (const Method of RPC_METHODS) {
		assert.match(
			Service,
			new RegExp(`async fn ${Method}\\(`),
			`GroveService.${Method} implemented`,
		);
	}
	// Lifecycle delegates to the live host.
	assert.match(
		Service,
		/self\s*\.server\s*\.LoadExtension\(&manifest\)\s*\.await/,
		"load_extension stages/loads through Struct::LoadExtension",
	);
	assert.match(
		Service,
		/self\s*\.server\s*\.host\s*\.UnloadExtension\(&id\)\s*\.await/,
		"unload_extension delegates to ExtensionHost::UnloadExtension",
	);
	assert.match(
		Service,
		/self\s*\.server\s*\.host\s*\.activate\(&id\)\s*\.await/,
		"activate_extension delegates to ExtensionHost::activate",
	);
	assert.match(
		Service,
		/self\s*\.server\s*\.host\s*\.deactivate\(&id\)\s*\.await/,
		"deactivate_extension delegates to ExtensionHost::deactivate",
	);
	assert.match(
		Service,
		/self\s*\.server\s*\.host\s*\.ExtensionManager\(\)\s*\.GetExtension\(&id\)\s*\.await/,
		"get_extension_status reads the extension manager",
	);
	assert.match(
		Service,
		/manager\s*\.ListExtensions\(\)\s*\.await/,
		"list_extensions reads the extension manager",
	);
	// API + configuration + WASM delegate to the helpers.
	assert.match(
		Service,
		/self\s*\.server\s*\.CallExtensionAPI\(request\.into_inner\(\)\)\s*\.await/,
		"extension_api_call dispatches through the API bridge helper",
	);
	assert.match(
		Service,
		/self\s*\.server\s*\.ReadConfiguration\(&id, &request\.keys\)\s*\.await/,
		"get_configuration reads the adapter configuration map",
	);
	assert.match(
		Service,
		/WriteConfiguration\(&id, request\.configuration, request\.merge\)/,
		"update_configuration writes the adapter configuration map",
	);
	assert.match(
		Service,
		/self\s*\.server\s*\.LoadWASMModule\(request\.into_inner\(\)\)\s*\.await/,
		"load_wasm_module dispatches through the module loader helper",
	);
	assert.match(
		Service,
		/self\s*\.server\s*\.UnloadWASMModule\(&id\)\s*\.await/,
		"unload_wasm_module dispatches through the module loader helper",
	);
	// Health reports live state/stats, not a constant.
	assert.match(
		Service,
		/let state = self\.server\.host\.state\(\)\.await;/,
		"health_check reads host state",
	);
	assert.match(
		Service,
		/let stats = self\.server\.host\.stats\(\)\.await;/,
		"health_check reads host stats",
	);
	assert.match(
		Service,
		/version:env!\("CARGO_PKG_VERSION"\)\.to_string\(\)/,
		"health_check reports the crate version",
	);
	// No stub-success shortcuts: every Ok response is built from host data.
	assert.doesNotMatch(
		Service,
		/Status::unimplemented|todo!\(|unreachable!\(/,
		"no unimplemented RPC stubs",
	);
});

test("API, WASM, loading and mapping helpers call the real crate APIs", () => {
	const API = GroveRead("Host/Server/Methods/API.rs");
	assert.match(
		API,
		/self\.host\.CallAPI\(call\)\.await/,
		"API helper calls ExtensionHost::CallAPI",
	);
	assert.match(
		API,
		/arguments:ArgumentsOf\(&request\.arguments\)/,
		"wire arguments decoded with ArgumentsOf",
	);
	assert.match(
		API,
		/serde_json::to_vec\(data\)/,
		"bridge data serialized to JSON bytes",
	);

	const WASM = GroveRead("Host/Server/Methods/WASM.rs");
	assert.match(
		WASM,
		/WASMRuntime::new\(config\.clone\(\)\)\.await/,
		"module load builds a runtime from the request limits",
	);
	assert.match(
		WASM,
		/ModuleLoaderImpl::new\(Arc::clone\(&runtime\), config\)/,
		"module load creates a ModuleLoader over that runtime",
	);
	assert.match(
		WASM,
		/\.LoadFromMemory\(&request\.wasm_bytes, ModuleSourceType::Memory\)/,
		"module load compiles through ModuleLoader::LoadFromMemory",
	);
	assert.match(
		WASM,
		/loaded\.loader\.UnloadModule\(&loaded\.module_id\)\.await/,
		"module unload unloads through the stored loader",
	);

	const Loading = GroveRead("Host/Server/Methods/Loading.rs");
	assert.match(
		Loading,
		/self\.host\.LoadExtension\(&path\)\.await/,
		"existing entry_point path loads through ExtensionHost::LoadExtension",
	);
	assert.match(
		Loading,
		/directory\.join\("package\.json"\)/,
		"staging writes package.json",
	);
	assert.match(
		Loading,
		/directory\.join\("extension\.wasm"\)/,
		"staging writes extension.wasm",
	);
	assert.match(
		Loading,
		/"main":"extension\.wasm"/,
		"staged manifest points main at extension.wasm",
	);
	assert.match(
		Loading,
		/self\.host\.LoadExtension\(&directory\)\.await/,
		"staged directory loads through ExtensionHost::LoadExtension",
	);

	const Mapping = GroveRead("Host/Server/Methods/Mapping.rs");
	assert.match(
		Mapping,
		/serde_json::from_slice::<serde_json::Value>\(bytes\)/,
		"arguments decode from JSON",
	);
	for (const State of ["Loaded", "Activated", "Deactivated", "Error"]) {
		assert.match(
			Mapping,
			new RegExp(`extension_status::State::${State}`),
			`status maps to ${State}`,
		);
	}
	assert.match(
		Mapping,
		/extension_event::EventType::ApiCall as i32/,
		"event kind names map from the generated enum",
	);
});

test("GroveEventStream streams filtered events from adapter broadcasts", () => {
	const Events = GroveRead("Host/Server/Methods/Events.rs");
	assert.match(
		Events,
		/#\[tonic::async_trait\]\s*impl GroveEventStream for HostService/,
		"GroveEventStream trait implemented",
	);
	assert.match(
		Events,
		/type SubscribeEventsStream = EventStream;/,
		"stream associated type wired",
	);
	assert.match(
		Events,
		/impl tonic::codegen::tokio_stream::Stream for EventStream/,
		"EventStream implements the tonic Stream bound",
	);
	assert.match(
		Events,
		/this\.receiver\.poll_recv\(cx\)/,
		"EventStream polls the broadcast receiver",
	);
	assert.match(
		Events,
		/MatchesFilter\(&this\.filter, &event\)/,
		"EventStream applies the subscription filter",
	);
	assert.match(
		Events,
		/self\.server\.events\.subscribe\(\)/,
		"subscribe_events creates a broadcast receiver",
	);
	for (const Kind of [
		"Activated",
		"Deactivated",
		"Error",
		"ApiCall",
		"ConfigurationChanged",
	]) {
		assert.match(
			GroveRead("Host/Server/Methods/Service.rs") +
				GroveRead("Host/Server/Methods/API.rs"),
			new RegExp(`EventType::${Kind}`),
			`${Kind} events are published`,
		);
	}
});

test("Host CLI verb is wired from parser to server", () => {
	const Verb = GroveRead("CLI/Verb.rs");
	assert.match(
		Verb,
		/#\[command\(name = "Host"\)\]\s*Host \{/,
		"Host verb declared with explicit command name",
	);
	for (const Field of [
		"ListenAddress",
		"Transport",
		"gRPCAddress",
		"Wasi",
		"MemoryLimitMb",
		"MaxExecutionTimeMs",
		"PreopenedDir",
		"PreopenedDirRw",
		"WasiEnv",
		"AllowNetwork",
		"CacheDir",
		"EnableCache",
	]) {
		assert.match(
			Verb,
			new RegExp(
				`${Field}:(?:String|bool|u64|Vec<String>|Option<PathBuf>)`,
			),
			`Host verb carries ${Field}`,
		);
	}
	const Fn = GroveRead("CLI/Run/Fn.rs");
	assert.match(Fn, /Some\(Enum::Host \{/, "Run::Fn matches the Host verb");
	assert.match(
		Fn,
		/use crate::CLI::Run::Modes::RunHost::Fn as RunHost;/,
		"RunHost imported under the same feature gate",
	);
	assert.match(
		GroveRead("CLI/Run/Modes.rs"),
		/#\[cfg\(all\(feature = "grpc", feature = "wasm", not\(target_arch = "wasm32"\)\)\)\]\s*pub mod RunHost;/,
		"RunHost mode declared behind the same gate",
	);
	const RunHost = GroveRead("CLI/Run/Modes/RunHost.rs");
	assert.match(
		RunHost,
		/RuntimeBuild::Struct::BuildHost\(/,
		"RunHost builds the host through RuntimeBuild",
	);
	assert.match(
		RunHost,
		/Host::Server::Struct::new\(Arc::new\(host\)\)/,
		"RunHost wraps the live host in the adapter",
	);
	assert.match(
		RunHost,
		/Host::Server::Methods::Serve::Fn\(server, ListenAddress\)\.await/,
		"RunHost serves the adapter on ListenAddress",
	);
	assert.match(
		RunHost,
		/if !activation\.success \{/,
		"RunHost aborts startup on a failed activation",
	);
});

test("profiles and Mountain stay honestly unavailable until a binary is built and launched", () => {
	assert.equal(
		Exists("Element/Grove/Target"),
		false,
		"no Element/Grove build tree",
	);
	for (const Binary of [
		"Target/debug/Grove.exe",
		"Target/release/Grove.exe",
	]) {
		assert.equal(Exists(Binary), false, `no built ${Binary}`);
	}
	assert.doesNotMatch(
		Read("Element/Mountain/Cargo.toml"),
		/\bGrove\s*=\s*\{/,
		"Mountain still has no Grove dependency",
	);
	assert.match(
		Read(
			"Element/Mountain/Configuration/Source/Route/Branch/Predicate/Extension_Host_Available.rs",
		),
		/!matches!\(\s*Route\.ExtensionHost,\s*ExtensionHost::Enum::Enum::GroveWASM\s*\)/,
		"GroveWASM stays unavailable in Mountain",
	);
	assert.match(
		Read(
			"Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/PostSetup.rs",
		),
		/ExtensionHost=GroveWASM is experimental\/unavailable: no runnable Grove host is launched/,
		"PostSetup still warns honestly",
	);
	const Registry = Read(
		"Element/Maintain/Configuration/Source/FeatureCore/Registry.rs",
	);
	assert.match(
		Registry,
		/Grove WASM extension-host tier gate \(experimental\/unavailable: declared only; no runnable Grove host is launched\)/,
		"registry summary still honest",
	);
	assert.match(
		Registry,
		/the Grove crate has a gRPC host server adapter \(Grove Host\) but no compiled host binary, no extension-host protocol client and Mountain has no Grove spawn path/,
		"registry implementation text matches the new adapter reality",
	);
	const Hosting = Read(
		"Element/Cocoon/Source/Configuration/Variants/Value/HostingVariants.ts",
	);
	const WasmStart = Hosting.indexOf("WASM: {");
	const WebWorkerStart = Hosting.indexOf("WebWorker: {", WasmStart);
	const WasmRow = Hosting.slice(WasmStart, WebWorkerStart);
	assert.match(
		WasmRow,
		/Mode: "Unsupported"/,
		"Cocoon WASM row still refuses",
	);
	assert.match(
		WasmRow,
		/Supported: false/,
		"Cocoon WASM row stays unsupported",
	);
});
