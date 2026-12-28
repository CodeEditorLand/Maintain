/**
 * # Maintain/Test/ServerVariantWiring.test.mjs: static checks for the
 * server/browser/node/headless/remote-web variant runtime wiring.
 *
 * Run with `node --test Element/Maintain/Test/ServerVariantWiring.test.mjs`.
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

test("Rest Server gate covers Server product plus Remote and Headless routes", () => {
	const Gate = Read("Element/Rest/Configuration/Source/Server/Gate/Serve.rs");
	const Module = Read("Element/Rest/Configuration/Source/Server/Gate.rs");
	assert.match(Module, /#\[path = "Gate\/Serve\.rs"\]\s*pub mod Serve;/);
	assert.match(Gate, /crate::Server::Gate::Product::Fn\(\)\.Serves\(\)/);
	for (const Route of ["Remote", "Headless", "R12", "R20", "R33"]) {
		assert.ok(
			Gate.includes(`"${Route}"`),
			`Server::Gate::Serve accepts ${Route}`,
		);
	}
	for (const Key of ["LandPreset", "LandBundleRoute", "LandRoute"]) {
		assert.ok(
			Gate.includes(`"${Key}"`),
			`Server::Gate::Serve reads ${Key}`,
		);
	}
});

test("Rest serve.js placement and bin launchers follow the Server gate", () => {
	const Candidate = Read(
		"Element/Rest/Configuration/Source/Artifact/Server/Candidate/Fn.rs",
	);
	assert.match(
		Candidate,
		/ends_with\("\/serve\.js"\)\s*\|\|\s*crate::Server::Gate::Serve::Fn\(\)/,
	);
	assert.match(Candidate, /if crate::Server::Gate::Serve::Fn\(\)\s*\{/);
	assert.match(
		Candidate,
		/format!\("\{\}\/bin\/\{Name\}\.cmd", Paths\.Target\)/,
	);
	assert.match(Candidate, /format!\("\{\}\/bin\/\{Name\}", Paths\.Target\)/);
	assert.match(Candidate, /include_str!\("\.\.\/Bin\/Windows\.cmd"\)/);
	assert.match(Candidate, /include_str!\("\.\.\/Bin\/Posix\.sh"\)/);
	assert.match(Candidate, /ProductServerApplicationName/);
	for (const Name of ["fiddee-server", "code-server-oss"]) {
		assert.ok(
			Candidate.includes(`"${Name}"`),
			`wrapper names include ${Name}`,
		);
	}
	assert.ok(
		existsSync(
			path.join(
				RepositoryRoot,
				"Element/Rest/Configuration/Source/Artifact/Server/Bin/Windows.cmd",
			),
		),
	);
	assert.ok(
		existsSync(
			path.join(
				RepositoryRoot,
				"Element/Rest/Configuration/Source/Artifact/Server/Bin/Posix.sh",
			),
		),
	);
});

test("Rest Flavor entries include the Node server entry for served Static and ExtensionHost routes", () => {
	const Entries = Read("Element/Rest/Configuration/Source/Flavor/Entries.rs");
	const Static = Entries.slice(
		Entries.indexOf("Enum::Static =>"),
		Entries.indexOf("Enum::ExtensionHost =>"),
	);
	const ExtensionHost = Entries.slice(
		Entries.indexOf("Enum::ExtensionHost =>"),
		Entries.indexOf("Enum::ExtensionHostWorker =>"),
	);
	assert.match(Static, /crate::Server::Gate::Serve::Fn\(\)/);
	assert.match(Static, /"vs\/server\/node\/server\.main\.js"/);
	assert.match(
		Static,
		/"vs\/workbench\/api\/node\/extensionHostProcess\.js"/,
	);
	assert.match(ExtensionHost, /crate::Server::Gate::Serve::Fn\(\)/);
	assert.match(ExtensionHost, /"vs\/server\/node\/server\.main\.js"/);
});

test("Mountain server launcher forwards the smoke-test-driver opt-in", () => {
	const Args = Read(
		"Element/Mountain/Configuration/Source/ProcessManagement/ServerManagement/Endpoint/Args.rs",
	);
	assert.match(Args, /"--enable-smoke-test-driver"/);
	assert.match(Args, /"Smoke", "VSCODE_SMOKE_TEST_DRIVER"/);
	assert.match(Args, /Hosted::Text::Truthy::Fn\(Value\)/);
	const Tests = Read(
		"Element/Mountain/Test/Route/Presets/Server_Args_And_URL.rs",
	);
	assert.match(Tests, /With_Smoke_Test_Driver/);
	assert.match(Tests, /--enable-smoke-test-driver/);
	assert.match(Tests, /Is_Enabled/);
});

test("Maintain derives the Tauri-Server host for the Remote preset as well as Product=Server", () => {
	const Decide = Read(
		"Element/Maintain/Configuration/Source/KnowledgeDCE/Decide.rs",
	);
	assert.match(Decide, /Product == "Server" \|\| Preset == "Remote"/);
	const Validate = Read(
		"Element/Maintain/Configuration/Source/KnowledgeDCE/Validate.rs",
	);
	assert.match(
		Validate,
		/Product == "Server" \|\| Preset == "Remote" => "Tauri-Server"/,
	);
});

test("Rest ServerSmoke covers headless mode, launcher layout and the smoke-test-driver opt-in", () => {
	const Smoke = Read("Element/Rest/Test/Upstream/ServerSmoke.mjs");
	assert.match(Smoke, /headless: \{/);
	assert.match(
		Smoke,
		/profiles: \['debug-headless', 'debug-headless-reactor', 'production-headless', 'production-headless-reactor'\]/,
	);
	assert.match(Smoke, /Smoke: '1'/);
	assert.match(Smoke, /'smoke-test-driver'/);
	assert.match(Smoke, /'launcher-wrapper'/);
	assert.match(Smoke, /'out-server-main'/);
	assert.match(Smoke, /'workbench-html'/);
	assert.match(Smoke, /'web-ui-endpoint'/);
	assert.match(Smoke, /Web UI available at/);
	assert.match(Smoke, /probeWebSocketUpgrade\(port\)/);
});

test("Maintain BrowserHostSmoke keeps browser-shell metadata and static host checks", () => {
	const Smoke = Read("Element/Maintain/Test/BrowserHostSmoke.mjs");
	for (const Variant of ["WorkerBrowser", "GroveWeb"]) {
		assert.ok(
			Smoke.includes(`'${Variant}'`),
			`browser-shell variant ${Variant}`,
		);
	}
	for (const Profile of [
		"debug-browser-bundled",
		"debug-browser-bundled-reactor",
		"debug-grove-web",
		"debug-grove-web-reactor",
		"production-grove-web",
		"production-grove-web-reactor",
	]) {
		assert.ok(
			Smoke.includes(`'${Profile}'`),
			`browser-shell profile ${Profile}`,
		);
	}
	for (const Check of [
		"package-layout",
		"build-metadata",
		"root-html",
		"bundle-entry",
		"worker-main",
		"worker-closure",
		"worker-descriptor-rewrite",
		"tree-aliases",
		"port-closed",
	]) {
		assert.ok(
			Smoke.includes(`'${Check}'`),
			`browser host smoke check ${Check}`,
		);
	}
	const Host = Read("Element/Maintain/Configuration/Source/Serve/MapPath.rs");
	assert.match(Host, /Clean\.starts_with\("\/vs\/"\)/);
	assert.match(Host, /Clean == "\/serve\.js"/);
	assert.match(Host, /Clean\.starts_with\("\/Host\/"\)/);
	assert.match(Host, /Clean\.starts_with\("\/out\/"\)/);
	assert.match(Host, /Clean\.starts_with\("\/Serve\/"\)/);
});
