/**
 * # Maintain/Test/VariantRuntimeProfiles.test.mjs: static checks over generated
 * variant profiles and the Reactor promotion registry.
 *
 * Authored-only static check; run with
 * `node --test Element/Maintain/Test/VariantRuntimeProfiles.test.mjs`.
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

const Profile = (name) => {
	const text = Read(`.config/land/generated/profiles/${name}.toml`);
	const values = {};
	for (const line of text.split(/\r?\n/)) {
		const match = /^([A-Za-z_][A-Za-z0-9_]*)\s*=\s*"([^"]*)"\s*$/.exec(
			line.trim(),
		);
		if (match) values[match[1]] = match[2];
	}
	return { text, values };
};

const VARIANT_EXPECTATIONS = [
	{
		boot: "false",
		bundleMode: "modules",
		bundleVariant: "electron",
		extensionHost: "WebWorker",
		name: "debug-worker",
		pack: "",
		preset: "Worker",
		product: "Static",
		variant: "Mountain",
	},
	{
		boot: "false",
		bundleMode: "bundled",
		bundleVariant: "electron",
		extensionHost: "WebWorker",
		name: "production-worker",
		pack: "",
		preset: "Worker",
		product: "Static",
		variant: "Mountain",
	},
	{
		boot: "true",
		bundleMode: "bundled",
		bundleVariant: "browser",
		extensionHost: "WebWorker",
		name: "debug-browser-bundled",
		pack: "browser",
		preset: "WorkerBrowser",
		product: "Static",
		variant: "Bundled/Browser",
	},
	{
		boot: "true",
		bundleMode: "modules",
		bundleVariant: "browser",
		extensionHost: "GroveWASM",
		name: "debug-grove-web",
		pack: "browser",
		preset: "GroveWeb",
		product: "Static",
		variant: "Bundled/Browser",
	},
	{
		boot: "true",
		bundleMode: "bundled",
		bundleVariant: "browser",
		extensionHost: "GroveWASM",
		name: "production-grove-web",
		pack: "browser",
		preset: "GroveWeb",
		product: "Static",
		variant: "Bundled/Browser",
	},
	{
		boot: "false",
		bundleMode: "modules",
		bundleVariant: "electron",
		extensionHost: "GroveWASM",
		name: "debug-grove",
		pack: "",
		preset: "Grove",
		product: "Static",
		variant: "Mountain",
	},
	{
		boot: "false",
		bundleMode: "modules",
		bundleVariant: "workbench",
		extensionHost: "ServerNode",
		name: "debug-server-node",
		pack: "",
		preset: "ServerNode",
		product: "Server",
		variant: "Node",
	},
	{
		boot: "false",
		bundleMode: "modules",
		bundleVariant: "browser",
		extensionHost: "ServerNode",
		name: "web-browser",
		pack: "",
		preset: "ServerBrowser",
		product: "Server",
		variant: "Browser",
	},
	{
		boot: "true",
		bundleMode: "modules",
		bundleVariant: "electron",
		extensionHost: "CocoonNode",
		name: "debug-embedded",
		pack: "workbench",
		preset: "Embedded",
		product: "Static",
		variant: "Bundled/Workbench",
	},
	{
		boot: "true",
		bundleMode: "modules",
		bundleVariant: "electron",
		extensionHost: "None",
		name: "debug-minimal",
		pack: "workbench",
		preset: "Minimal",
		product: "Static",
		variant: "Bundled/Workbench",
	},
];

test("generated variant profiles declare their extension host and bundle route", () => {
	for (const expected of VARIANT_EXPECTATIONS) {
		const { values } = Profile(expected.name);
		assert.equal(
			values.LandExtensionHost,
			expected.extensionHost,
			`${expected.name}: LandExtensionHost`,
		);
		assert.equal(
			values.LandPreset,
			expected.preset,
			`${expected.name}: LandPreset`,
		);
		assert.equal(
			values.Variant,
			expected.variant,
			`${expected.name}: Variant`,
		);
		assert.equal(
			values.LandBundleVariant,
			expected.bundleVariant,
			`${expected.name}: LandBundleVariant`,
		);
		assert.equal(
			values.LandBundleMode,
			expected.bundleMode,
			`${expected.name}: LandBundleMode`,
		);
		assert.equal(
			values.Product,
			expected.product,
			`${expected.name}: Product`,
		);
		assert.equal(values.Boot, expected.boot, `${expected.name}: Boot`);
		assert.equal(values.Pack, expected.pack, `${expected.name}: Pack`);
	}
});

test("GroveWASM profiles carry the honest experimental/unavailable header", () => {
	for (const name of [
		"debug-grove",
		"debug-grove-web",
		"production-grove",
		"production-grove-web",
	]) {
		const { text, values } = Profile(name);
		assert.equal(values.LandExtensionHost, "GroveWASM", `${name}: host`);
		assert.match(
			text,
			/^# Extension host: GroveWASM \(experimental\/unavailable: no runnable Grove host is launched; extensions disabled\)$/m,
			`${name}: header`,
		);
	}
	for (const name of [
		"debug-worker",
		"debug-browser-bundled",
		"debug-embedded",
		"debug-minimal",
		"debug-server-node",
	]) {
		assert.doesNotMatch(
			Profile(name).text,
			/experimental\/unavailable/,
			`${name}: no Grove note`,
		);
	}
});

test("browser-shell profiles use the static host route and Rest server profiles the Server product", () => {
	for (const name of [
		"debug-browser-bundled",
		"debug-browser-bundled-reactor",
		"debug-grove-web",
		"debug-grove-web-reactor",
		"production-grove-web",
		"production-grove-web-reactor",
	]) {
		const { values } = Profile(name);
		assert.equal(values.Product, "Static", `${name}: Product`);
		assert.equal(
			values.LandBundleVariant,
			"browser",
			`${name}: LandBundleVariant`,
		);
		assert.equal(values.Variant, "Bundled/Browser", `${name}: Variant`);
	}
	for (const name of [
		"debug-server-node",
		"debug-server-node-reactor",
		"production-server-node",
		"web-browser",
		"web-browser-reactor",
	]) {
		const { values } = Profile(name);
		assert.equal(values.Product, "Server", `${name}: Product`);
		assert.equal(values.LandExtensionHost, "ServerNode", `${name}: host`);
	}
});

const ArrayLiteral = (text, name) => {
	const match = new RegExp(
		`(?:pub\\s+)?const\\s+${name}\\s*:[^=]*=\\s*&?\\[([\\s\\S]*?)\\];`,
	).exec(text);
	assert.ok(match, `array literal ${name} not found`);
	return [...match[1].matchAll(/"([^"]+)"/g)].map((each) => each[1]);
};

test("Reactor umbrella registry and Mountain manifest agree on the 46-member umbrella with no pending opt-in actors", () => {
	const manifest = Read("Element/Mountain/Cargo.toml");
	const registry = Read(
		"Element/Maintain/Configuration/Source/FeatureCore/Registry.rs",
	);
	const backendMatch = /^ReactorBackend\s*=\s*\[([\s\S]*?)^\]/m.exec(
		manifest,
	);
	assert.ok(backendMatch, "ReactorBackend feature list not found");
	const backendMembers = [...backendMatch[1].matchAll(/"([^"]+)"/g)].map(
		(each) => each[1],
	);
	const declared = [
		...manifest.matchAll(/^(Reactor[A-Z][A-Za-z0-9_]*)\s*=/gm),
	].map((each) => each[1]);
	const umbrella = ArrayLiteral(registry, "Reactor_Umbrella_Members");
	const notUmbrella = ArrayLiteral(registry, "Reactor_Not_Umbrella");
	assert.deepEqual(
		[...backendMembers].sort(),
		[...umbrella].sort(),
		"Cargo ReactorBackend members must equal Registry Reactor_Umbrella_Members",
	);
	assert.equal(
		umbrella.length,
		46,
		"ReactorBackend carries all 46 declared Reactor* leaves",
	);
	assert.deepEqual(
		[...notUmbrella].sort(),
		[],
		"no declared Reactor* actor remains outside the umbrella",
	);
	for (const promoted of [
		"ReactorGitProcess",
		"ReactorNotificationProgress",
		"ReactorSCMReplay",
	]) {
		assert.ok(
			umbrella.includes(promoted),
			`${promoted} is a ReactorBackend umbrella member`,
		);
		assert.ok(
			!notUmbrella.includes(promoted),
			`${promoted} is no longer a pending opt-in actor`,
		);
	}
	const expectedDeclared = declared
		.filter((name) => name !== "ReactorBackend")
		.sort();
	assert.deepEqual(
		[...umbrella, ...notUmbrella].sort(),
		expectedDeclared,
		"every declared Reactor* feature is an umbrella member or a documented opt-in",
	);
	assert.equal(
		new Set([...umbrella, ...notUmbrella]).size,
		umbrella.length + notUmbrella.length,
		"umbrella and opt-in lists are disjoint",
	);
	const defaultMatch = /^default\s*=\s*\[([\s\S]*?)^\]/m.exec(manifest);
	assert.ok(defaultMatch, "default feature list not found");
	assert.doesNotMatch(
		defaultMatch[1],
		/Reactor[A-Z]/,
		"Reactor* features stay out of default",
	);
});

test("SCM replay actor keeps the fixed retained-ceiling default and regression test", () => {
	const limits = Read(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/SCM/Replay/Limits.rs",
	);
	const tests = Read(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/SCM/Replay/Test.rs",
	);
	const replay = Read(
		"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/SCM/Replay.rs",
	);
	assert.match(limits, /MaxRetained:super::MaxRetained,/);
	assert.doesNotMatch(limits, /super::super::MaxRetained/);
	assert.match(tests, /fn DefaultLimitsMatchLegacyRetainedCeiling\(\)/);
	assert.match(tests, /Limits::default\(\)\.MaxRetained, super::MaxRetained/);
	assert.match(replay, /pub\(super\) const MaxRetained:usize = 4096;/);
	for (const [feature, file, gateFile, fallbackFile] of [
		[
			"ReactorSCMReplay",
			"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/SCM/Replay.rs",
			"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/SCM/Replay.rs",
			"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/SCM/Replay.rs",
		],
		[
			"ReactorNotificationProgress",
			"Element/Mountain/Configuration/Source/IPC/NotificationProgress.rs",
			"Element/Mountain/Configuration/Source/IPC.rs",
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/UI/Notification/NotificationUpdateProgress.rs",
		],
		[
			"ReactorGitProcess",
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Process.rs",
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git.rs",
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Shared/RunGit/Fn.rs",
		],
	]) {
		assert.ok(
			existsSync(path.join(RepositoryRoot, file)),
			`${feature}: ${file} exists`,
		);
		assert.match(
			Read(gateFile),
			new RegExp(`cfg\\(feature = "${feature}"\\)`),
			`${feature}: module feature gate in ${gateFile}`,
		);
		assert.match(
			Read(fallbackFile),
			new RegExp(`cfg\\(not\\(feature = "${feature}"\\)\\)`),
			`${feature}: legacy fallback branch in ${fallbackFile}`,
		);
	}
});
