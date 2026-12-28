#!/usr/bin/env node
// Element/Maintain/Test/BrowserHostSmoke.mjs — HTTP smoke for a packaged
// browser-shell Rest tree (WorkerBrowser / GroveWeb profiles) served by the
// Rust `Maintain Serve` static host (`Stage::Server` -> `<app>/serve.js`
// launcher -> `Maintain Serve --Root <tree> -- <arguments>`).
//
// Starts <package>/app/node.exe serve.js --start-server --host 127.0.0.1
// --port <free> --without-connection-token --accept-server-license-terms
// (the static host ignores the Rest server flags and reads only --host/--port),
// verifies the Sky page, CSP, bundle mount, the compiled worker host closure
// under /Static/Application/vs/, the iframe HTML, the rewritten worker
// descriptor in webWorkerExtensionHost.js, Tree aliases and negative paths,
// then kills the host and confirms the loopback port is closed again.
//
// No dependencies; Node >= 18. Explicit invocation only (never a lifecycle
// hook or a default build). Owner: Maintain (the static host lives here).

import { spawn, spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import net from "node:net";
import path from "node:path";
import process from "node:process";

const VERSION = "1.0.0";
const DEFAULT_TIMEOUT_MS = 60_000;
const HEALTH_POLL_MS = 200;
const REQUEST_TIMEOUT_MS = 10_000;
const LOG_LIMIT = 2_000_000;
const IMPORT_FILE_LIMIT = 300;
const IMPORT_DEPTH_LIMIT = 4;

const BROWSER_SHELL_VARIANTS = ["WorkerBrowser", "GroveWeb"];
const BROWSER_SHELL_PROFILES = [
	"debug-browser-bundled",
	"debug-browser-bundled-reactor",
	"debug-grove-web",
	"debug-grove-web-reactor",
	"production-grove-web",
	"production-grove-web-reactor",
];

const USAGE = `BrowserHostSmoke.mjs ${VERSION} — packaged Land browser-shell static host smoke

Usage:
  node Element/Maintain/Test/BrowserHostSmoke.mjs --package <app dir> [options]

Options:
  --package <dir>   Packaged app directory containing node.exe and serve.js
                    (a package root containing app\\ is also accepted).
  --port <n>        Loopback port for the host (default: 0 = pick a free port).
  --timeout <ms>    Startup timeout for GET / (default: ${DEFAULT_TIMEOUT_MS}).
  --json            Print one JSON result object and nothing else on stdout.
  --help, -h        Show this help.

Exit codes: 0 all required checks passed, 1 a check failed, 2 usage/setup error.

Checks: package-layout, build-metadata, health, root-html (CSP, module script,
bundle mount), bundle-entry, worker-main, worker-closure (static relative
imports), worker-iframe, worker-descriptor-rewrite, vs-alias, tree-aliases,
negative-/out/vs/..., negative-/serve.js, negative-/Host/index.html,
port-closed.`;

function parseArguments(argv) {
	const result = {
		help: false,
		json: false,
		package: null,
		port: 0,
		timeout: DEFAULT_TIMEOUT_MS,
	};
	for (let index = 0; index < argv.length; index += 1) {
		const argument = argv[index];
		const equals = argument.indexOf("=");
		const key = equals >= 0 ? argument.slice(0, equals) : argument;
		const inline = equals >= 0 ? argument.slice(equals + 1) : null;
		const value = () => {
			if (inline !== null) return inline;
			if (index + 1 >= argv.length)
				throw new Error(`Missing value for ${key}`);
			index += 1;
			return argv[index];
		};
		switch (key) {
			case "--package":
				result.package = value();
				break;
			case "--port":
				result.port = Number(value());
				break;
			case "--timeout":
				result.timeout = Number(value());
				break;
			case "--json":
				result.json = true;
				break;
			case "--help":
			case "-h":
				result.help = true;
				break;
			default:
				throw new Error(`Unknown option: ${key}`);
		}
	}
	if (result.help) return result;
	if (!result.package) throw new Error("--package is required");
	if (
		!Number.isInteger(result.port) ||
		result.port < 0 ||
		result.port > 65535
	) {
		throw new Error(
			`--port must be an integer 0..65535 (got ${result.port})`,
		);
	}
	if (!Number.isFinite(result.timeout) || result.timeout < 1000) {
		throw new Error(
			`--timeout must be a number >= 1000 (got ${result.timeout})`,
		);
	}
	return result;
}

const sleep = (milliseconds) =>
	new Promise((resolve) => setTimeout(resolve, milliseconds));

function isPortOpen(port, host = "127.0.0.1", timeoutMilliseconds = 700) {
	return new Promise((resolve) => {
		const socket = net.connect({ host, port });
		let settled = false;
		const finish = (open) => {
			if (settled) return;
			settled = true;
			socket.destroy();
			resolve(open);
		};
		socket.setTimeout(timeoutMilliseconds);
		socket.once("connect", () => finish(true));
		socket.once("timeout", () => finish(false));
		socket.once("error", () => finish(false));
	});
}

async function getFreePort() {
	for (let attempt = 0; attempt < 20; attempt += 1) {
		const port = await new Promise((resolve, reject) => {
			const server = net.createServer();
			server.unref();
			server.once("error", reject);
			server.listen(0, "127.0.0.1", () => {
				const address = server.address();
				const found =
					typeof address === "object" && address ? address.port : 0;
				server.close(() => resolve(found));
			});
		});
		if (port > 0) return port;
	}
	throw new Error("Could not pick a free loopback port");
}

function resolveApplicationDirectory(packageArgument) {
	const absolute = path.resolve(packageArgument);
	if (
		existsSync(path.join(absolute, "serve.js")) &&
		existsSync(path.join(absolute, "node.exe"))
	)
		return absolute;
	const nested = path.join(absolute, "app");
	if (
		existsSync(path.join(nested, "serve.js")) &&
		existsSync(path.join(nested, "node.exe"))
	)
		return nested;
	return absolute;
}

function extractAssetReferences(html, baseURL) {
	const references = [];
	const seen = new Set();
	const origin = new URL(baseURL).origin;
	const expression = /\b(?:href|src)\s*=\s*(?:"([^"]*)"|'([^']*)')/gi;
	let match;
	while ((match = expression.exec(html)) !== null) {
		const raw = (match[1] ?? match[2] ?? "").trim();
		if (
			!raw ||
			raw.startsWith("#") ||
			raw.startsWith("data:") ||
			raw.startsWith("blob:") ||
			raw.startsWith("javascript:") ||
			raw.includes("{{")
		)
			continue;
		let url;
		try {
			url = new URL(raw, baseURL);
		} catch {
			continue;
		}
		if (url.origin !== origin || seen.has(url.href)) continue;
		seen.add(url.href);
		references.push({ raw, url: url.href });
	}
	return references;
}

function extractStaticImports(text) {
	const specifiers = new Set();
	for (const expression of [
		/from\s*["']([^"']+)["']/g,
		/import\s*["']([^"']+)["']/g,
	]) {
		let match;
		while ((match = expression.exec(text)) !== null) {
			const specifier = match[1];
			if (specifier.startsWith(".") || specifier.startsWith("/"))
				specifiers.add(specifier);
		}
	}
	return [...specifiers];
}

function tail(text, maximum = 4000) {
	return text.length > maximum ? text.slice(-maximum) : text;
}

function waitForExit(child, timeoutMilliseconds) {
	return new Promise((resolve) => {
		if (child.exitCode !== null || child.signalCode !== null) {
			resolve(true);
			return;
		}
		let done = false;
		const finish = (exited) => {
			if (done) return;
			done = true;
			clearTimeout(timer);
			resolve(exited);
		};
		const timer = setTimeout(() => finish(false), timeoutMilliseconds);
		child.once("exit", () => finish(true));
	});
}

async function stopChild(child) {
	if (!child || child.exitCode !== null || child.signalCode !== null) return;
	try {
		if (process.platform === "win32") {
			spawnSync("taskkill", ["/PID", String(child.pid), "/T", "/F"], {
				stdio: "ignore",
				timeout: 10_000,
				windowsHide: true,
			});
		} else {
			child.kill("SIGTERM");
		}
	} catch {
		/* fall through to kill */
	}
	if (!(await waitForExit(child, 8000))) {
		try {
			child.kill("SIGKILL");
		} catch {
			/* ignore */
		}
		await waitForExit(child, 3000);
	}
}

async function main() {
	let arguments_;
	try {
		arguments_ = parseArguments(process.argv.slice(2));
	} catch (error) {
		console.error(`browser-host-smoke: ${error.message}\n\n${USAGE}`);
		process.exitCode = 2;
		return;
	}
	if (arguments_.help) {
		console.log(USAGE);
		return;
	}

	const startedAt = Date.now();
	const applicationDirectory = resolveApplicationDirectory(
		arguments_.package,
	);
	const nodeExecutable = path.join(applicationDirectory, "node.exe");
	const serveScript = path.join(applicationDirectory, "serve.js");
	const packageRoot = path.dirname(applicationDirectory);
	const buildPath = path.join(packageRoot, "BUILD.json");
	const checks = [];
	const warnings = [];
	const addCheck = (id, ok, required, detail, extra = {}) => {
		checks.push({ id, ok: Boolean(ok), required, detail, ...extra });
	};

	let build = null;
	if (existsSync(buildPath)) {
		try {
			build = JSON.parse(readFileSync(buildPath, "utf8"));
		} catch (error) {
			warnings.push(`BUILD.json is not valid JSON: ${error.message}`);
		}
	}

	const layoutOk = existsSync(nodeExecutable) && existsSync(serveScript);
	addCheck(
		"package-layout",
		layoutOk,
		true,
		layoutOk
			? `node.exe + serve.js found in ${applicationDirectory}`
			: `missing ${existsSync(nodeExecutable) ? "" : "node.exe "}${existsSync(serveScript) ? "" : "serve.js "}in ${applicationDirectory}`,
		{ applicationDirectory, nodeExecutable, serveScript },
	);

	if (build) {
		const problems = [];
		if (build.source !== "Rest")
			problems.push(`source=${build.source} (expected Rest)`);
		if (
			build.httpEntrypointPresent !== true ||
			build.httpEntrypoint !== "serve.js"
		) {
			problems.push(
				`httpEntrypoint=${build.httpEntrypoint ?? "null"}/${build.httpEntrypointPresent}`,
			);
		}
		if (!BROWSER_SHELL_VARIANTS.includes(String(build.variant ?? ""))) {
			problems.push(
				`variant=${build.variant} (expected ${BROWSER_SHELL_VARIANTS.join(" or ")})`,
			);
		}
		if (!BROWSER_SHELL_PROFILES.includes(String(build.profile ?? ""))) {
			problems.push(
				`profile=${build.profile} (expected one of ${BROWSER_SHELL_PROFILES.join(", ")})`,
			);
		}
		addCheck(
			"build-metadata",
			problems.length === 0,
			true,
			problems.length === 0
				? `BUILD.json: source=${build.source} variant=${build.variant} flavor=${build.flavor} profile=${build.profile} httpEntrypoint=${build.httpEntrypoint}`
				: problems.join("; "),
			{ buildPath, commit: build.commit, createdAt: build.createdAt },
		);
	} else {
		addCheck(
			"build-metadata",
			true,
			false,
			`no BUILD.json beside app\\ (${buildPath})`,
		);
	}

	const result = {
		applicationDirectory,
		bundle: null,
		checks,
		durationMs: 0,
		host: null,
		ok: false,
		packageRoot,
		port: arguments_.port || null,
		root: null,
		script: "browser-host-smoke.mjs",
		startedAt: new Date(startedAt).toISOString(),
		url: null,
		version: VERSION,
		warnings,
		worker: null,
	};

	if (!layoutOk) {
		result.durationMs = Date.now() - startedAt;
		return finish(result, arguments_, null);
	}

	let port = arguments_.port;
	if (port === 0) {
		try {
			port = await getFreePort();
		} catch (error) {
			addCheck("port-selection", false, true, error.message);
			result.durationMs = Date.now() - startedAt;
			return finish(result, arguments_, null);
		}
	} else if (await isPortOpen(port)) {
		addCheck(
			"port-selection",
			false,
			true,
			`port ${port} is already in use on 127.0.0.1; refusing to test another process`,
		);
		result.durationMs = Date.now() - startedAt;
		return finish(result, arguments_, null);
	}
	result.port = port;
	const baseURL = `http://127.0.0.1:${port}/`;
	result.url = baseURL;

	const hostArguments = [
		"serve.js",
		"--start-server",
		"--host",
		"127.0.0.1",
		"--port",
		String(port),
		"--without-connection-token",
		"--accept-server-license-terms",
	];
	let child;
	let logText = "";
	let exitInfo = null;
	const appendLog = (chunk) => {
		logText += chunk.toString();
		if (logText.length > LOG_LIMIT)
			logText = logText.slice(-Math.floor(LOG_LIMIT * 0.75));
	};
	try {
		child = spawn(nodeExecutable, hostArguments, {
			cwd: applicationDirectory,
			env: { ...process.env },
			stdio: ["ignore", "pipe", "pipe"],
			windowsHide: true,
		});
		child.stdout.on("data", appendLog);
		child.stderr.on("data", appendLog);
		child.on("error", (error) => {
			appendLog(`\n[spawn error] ${error.message}\n`);
		});
		child.on("exit", (code, signal) => {
			exitInfo = { at: Date.now(), code, signal };
		});
	} catch (error) {
		addCheck("spawn", false, true, `spawn failed: ${error.message}`);
		result.durationMs = Date.now() - startedAt;
		return finish(result, arguments_, null);
	}
	result.host = {
		commandLine: [nodeExecutable, ...hostArguments],
		pid: child.pid ?? null,
	};

	const healthDeadline = Date.now() + arguments_.timeout;
	let healthOk = false;
	let lastHealthError = "no response yet";
	let lastStatus = null;
	while (Date.now() < healthDeadline && !exitInfo) {
		try {
			const response = await fetch(baseURL, {
				redirect: "manual",
				signal: AbortSignal.timeout(2000),
			});
			lastStatus = response.status;
			await response.arrayBuffer().catch(() => {});
			if (response.status === 200) {
				healthOk = true;
				break;
			}
			lastHealthError = `GET / returned HTTP ${response.status}`;
		} catch (error) {
			lastHealthError = error.message;
		}
		await sleep(HEALTH_POLL_MS);
	}
	if (!healthOk) {
		addCheck(
			"health",
			false,
			true,
			`GET / did not answer 200 within ${arguments_.timeout} ms (last status=${lastStatus ?? "none"}, last error=${lastHealthError})${exitInfo ? `; host exited code=${exitInfo.code} signal=${exitInfo.signal}` : ""}`,
		);
	} else {
		addCheck(
			"health",
			true,
			true,
			`GET / answered 200 after ${Date.now() - startedAt} ms`,
		);
	}

	const httpGet = async (pathOrURL) => {
		const url = new URL(pathOrURL, baseURL).href;
		try {
			const response = await fetch(url, {
				redirect: "manual",
				signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS),
			});
			const buffer = Buffer.from(await response.arrayBuffer());
			return {
				buffer,
				contentType: response.headers.get("content-type") || "",
				error: null,
				status: response.status,
				url,
			};
		} catch (error) {
			return {
				buffer: Buffer.alloc(0),
				contentType: "",
				error: error.message,
				status: null,
				url,
			};
		}
	};

	if (healthOk) {
		const root = await httpGet("/");
		const html = root.buffer.toString("utf8");
		const markers = {
			astroChunk: /\/_astro\//.test(html),
			contentSecurityPolicy:
				/http-equiv=["']Content-Security-Policy["']/i.test(html),
			frameSelf: /frame-src[^;]*'self'/.test(html),
			moduleScript: /<script[^>]+type=["']module["']/i.test(html),
			noUnresolvedTemplate: !/\{\{[A-Z_]+\}\}/.test(html),
			scriptSelf: /script-src[^;]*'self'/.test(html),
		};
		const references = extractAssetReferences(html, root.url);
		const missingReferences = [];
		for (const reference of references) {
			const asset = await httpGet(reference.url);
			if (asset.status !== 200)
				missingReferences.push(
					`${new URL(reference.url).pathname}(${asset.status ?? asset.error})`,
				);
		}
		const rootOk =
			root.status === 200 &&
			root.contentType.toLowerCase().includes("text/html") &&
			markers.contentSecurityPolicy &&
			markers.scriptSelf &&
			markers.frameSelf &&
			markers.moduleScript &&
			markers.astroChunk &&
			markers.noUnresolvedTemplate &&
			missingReferences.length === 0;
		addCheck(
			"root-html",
			rootOk,
			true,
			`GET / -> HTTP ${root.status ?? "ERR"} content-type=${root.contentType || "none"}; markers=${Object.entries(
				markers,
			)
				.map(([key, value]) => `${key}:${value ? "ok" : "MISSING"}`)
				.join(
					",",
				)}; references=${references.length - missingReferences.length}/${references.length}${missingReferences.length ? ` missing=${missingReferences.join(",")}` : ""}`,
		);
		result.root = {
			bytes: root.buffer.length,
			contentType: root.contentType,
			markers,
			references: references.map((reference) => reference.raw),
			status: root.status,
		};

		// Bundle mount: bundled profiles mount the Rest workbench under
		// /RestBundle/browser/; modules profiles (debug-grove-web*) mount Sky's
		// bundled Browser pack under /Static/Bundled/Browser/.
		const restBundleEntry = await httpGet(
			"/RestBundle/browser/workbench.entry.js",
		);
		let bundleKind = null;
		let bundleDetail = "";
		if (
			restBundleEntry.status === 200 &&
			restBundleEntry.buffer.length > 0
		) {
			bundleKind = "RestBundle";
			bundleDetail = `/RestBundle/browser/workbench.entry.js -> HTTP 200 (${restBundleEntry.buffer.length} bytes)`;
		} else {
			const scriptReferences = references.filter(
				(reference) =>
					new URL(reference.url).pathname.startsWith("/_astro/") &&
					new URL(reference.url).pathname.endsWith(".js"),
			);
			for (const reference of scriptReferences) {
				const chunk = await httpGet(reference.url);
				if (
					chunk.status === 200 &&
					chunk.buffer
						.toString("utf8")
						.includes("/Static/Bundled/Browser/")
				) {
					bundleKind = "StaticBundledBrowser";
					bundleDetail = `/_astro chunk ${new URL(reference.url).pathname} references /Static/Bundled/Browser/`;
					break;
				}
			}
		}
		result.bundle = { detail: bundleDetail, kind: bundleKind };
		addCheck(
			"bundle-entry",
			bundleKind !== null,
			true,
			bundleDetail ||
				"neither /RestBundle/browser/workbench.entry.js nor a /Static/Bundled/Browser/ reference was found",
		);

		// Worker host closure under /Static/Application/vs/.
		const workerMainPath =
			"/Static/Application/vs/workbench/api/worker/extensionHostWorkerMain.js";
		const workerMain = await httpGet(workerMainPath);
		const workerMainOk =
			workerMain.status === 200 &&
			workerMain.contentType.toLowerCase().includes("javascript") &&
			workerMain.buffer.length > 0;
		addCheck(
			"worker-main",
			workerMainOk,
			true,
			`GET ${workerMainPath} -> HTTP ${workerMain.status ?? "ERR"} content-type=${workerMain.contentType || "none"} ${workerMain.buffer.length} bytes`,
		);

		const visited = new Map();
		const missing = [];
		const queue = [{ depth: 0, url: new URL(workerMainPath, baseURL) }];
		let truncated = false;
		while (queue.length > 0) {
			const next = queue.shift();
			if (visited.has(next.url.href)) continue;
			if (visited.size >= IMPORT_FILE_LIMIT) {
				truncated = true;
				break;
			}
			const fetched =
				next.url.href === new URL(workerMainPath, baseURL).href
					? workerMain
					: await httpGet(next.url.href);
			const ok =
				fetched.status === 200 &&
				fetched.contentType.toLowerCase().includes("javascript");
			visited.set(next.url.href, { ok, status: fetched.status });
			if (!ok) {
				missing.push(
					`${next.url.pathname}(${fetched.status ?? fetched.error})`,
				);
				continue;
			}
			if (next.depth >= IMPORT_DEPTH_LIMIT) continue;
			for (const specifier of extractStaticImports(
				fetched.buffer.toString("utf8"),
			)) {
				let target;
				try {
					target = new URL(specifier, next.url);
				} catch {
					continue;
				}
				if (target.origin !== new URL(baseURL).origin) continue;
				if (!target.pathname.startsWith("/Static/Application/vs/"))
					continue;
				if (!visited.has(target.href))
					queue.push({ depth: next.depth + 1, url: target });
			}
		}
		result.worker = { files: visited.size, missing, truncated };
		addCheck(
			"worker-closure",
			workerMainOk && missing.length === 0 && visited.size > 1,
			true,
			`static import closure of extensionHostWorkerMain.js: files=${visited.size}${truncated ? ` (capped at ${IMPORT_FILE_LIMIT})` : ""}, missing=${missing.length}${missing.length ? ` (${missing.slice(0, 8).join(", ")})` : ""}`,
		);

		const iframePath =
			"/Static/Application/vs/workbench/services/extensions/worker/webWorkerExtensionHostIframe.html";
		const iframe = await httpGet(iframePath);
		const iframeOk =
			iframe.status === 200 &&
			iframe.contentType.toLowerCase().includes("text/html") &&
			iframe.buffer.toString("utf8").includes("<html");
		addCheck(
			"worker-iframe",
			iframeOk,
			true,
			`GET ${iframePath} -> HTTP ${iframe.status ?? "ERR"} content-type=${iframe.contentType || "none"} ${iframe.buffer.length} bytes`,
		);

		const extensionHostPath =
			"/Static/Application/vs/workbench/services/extensions/browser/webWorkerExtensionHost.js";
		const extensionHost = await httpGet(extensionHostPath);
		const extensionHostText = extensionHost.buffer.toString("utf8");
		const descriptor = {
			iframeURL: extensionHostText.includes(
				"/Static/Application/vs/workbench/services/extensions/worker/webWorkerExtensionHostIframe.html",
			),
			rewriteMarker: extensionHostText.includes(
				"__LAND_WORKER_URLS_REWRITTEN__",
			),
			workerURL: extensionHostText.includes(
				"/Static/Application/vs/workbench/api/worker/extensionHostWorkerMain.js",
			),
		};
		const descriptorOk =
			extensionHost.status === 200 &&
			descriptor.workerURL &&
			descriptor.iframeURL;
		addCheck(
			"worker-descriptor-rewrite",
			descriptorOk,
			true,
			`GET ${extensionHostPath} -> HTTP ${extensionHost.status ?? "ERR"}; ${JSON.stringify(descriptor)}${descriptorOk ? "" : " (stale compiled tree: restage Rest server with Rewrite::Resource::Worker)"}`,
		);

		// Bare `/vs/*` alias (non-bundled Sky Browser entry and upstream modules
		// that request `/vs/...` at the origin root) maps to the compiled tree.
		const vsAlias = await httpGet(
			"/vs/workbench/api/worker/extensionHostWorkerMain.js",
		);
		const vsAliasOk =
			vsAlias.status === 200 &&
			vsAlias.contentType.toLowerCase().includes("javascript") &&
			vsAlias.buffer.length > 0;
		addCheck(
			"vs-alias",
			vsAliasOk,
			true,
			`GET /vs/workbench/api/worker/extensionHostWorkerMain.js -> HTTP ${vsAlias.status ?? "ERR"} content-type=${vsAlias.contentType || "none"} ${vsAlias.buffer.length} bytes`,
		);

		const seti = await httpGet(
			"/Static/Application/extensions/theme-seti/package.json",
		);
		let setiName = null;
		try {
			setiName = JSON.parse(seti.buffer.toString("utf8")).name ?? null;
		} catch {
			/* reported below */
		}
		const product = await httpGet("/Static/Application/product.json");
		let productName = null;
		try {
			productName =
				JSON.parse(product.buffer.toString("utf8")).nameShort ?? null;
		} catch {
			/* reported below */
		}
		const treeAliasesOk =
			seti.status === 200 &&
			setiName === "theme-seti" &&
			product.status === 200 &&
			Boolean(productName);
		addCheck(
			"tree-aliases",
			treeAliasesOk,
			true,
			`/Static/Application/extensions/theme-seti/package.json -> HTTP ${seti.status ?? "ERR"} name=${setiName ?? "unreadable"}; /Static/Application/product.json -> HTTP ${product.status ?? "ERR"} nameShort=${productName ?? "unreadable"}`,
		);

		for (const negativePath of [
			"/out/vs/workbench/api/worker/extensionHostWorker.js",
			"/serve.js",
			"/Host/index.html",
		]) {
			const negative = await httpGet(negativePath);
			addCheck(
				`negative-${negativePath}`,
				negative.status === 404,
				true,
				`GET ${negativePath} -> HTTP ${negative.status ?? "ERR"} (expected 404)`,
			);
		}
	} else {
		for (const id of [
			"root-html",
			"bundle-entry",
			"worker-main",
			"worker-closure",
			"worker-iframe",
			"worker-descriptor-rewrite",
			"vs-alias",
			"tree-aliases",
			"negative-/out/vs/workbench/api/worker/extensionHostWorker.js",
			"negative-/serve.js",
			"negative-/Host/index.html",
		]) {
			addCheck(id, false, true, "skipped: host did not become healthy");
		}
	}

	result.host = {
		...(result.host ?? {}),
		exit: exitInfo,
		logTail: tail(logText, 8000),
	};
	await stopChild(child);
	let portClosed = false;
	const closeDeadline = Date.now() + 10_000;
	while (Date.now() < closeDeadline) {
		if (!(await isPortOpen(port))) {
			portClosed = true;
			break;
		}
		await sleep(200);
	}
	addCheck(
		"port-closed",
		portClosed,
		true,
		portClosed
			? `127.0.0.1:${port} no longer accepts connections after killing pid ${child.pid}`
			: `127.0.0.1:${port} is still accepting connections after killing pid ${child.pid}`,
	);
	result.host.finalExit = exitInfo;
	result.durationMs = Date.now() - startedAt;
	return finish(result, arguments_, child);
}

function finish(result, arguments_, child) {
	const requiredFailed = result.checks.filter(
		(check) => check.required && !check.ok,
	);
	result.ok = requiredFailed.length === 0;
	result.summary = {
		checks: result.checks.length,
		failed: result.checks
			.filter((check) => !check.ok)
			.map((check) => check.id),
		requiredFailed: requiredFailed.length,
	};
	if (arguments_.json) {
		process.stdout.write(`${JSON.stringify(result, null, 2)}\n`);
	} else {
		console.log(`Land browser host smoke — ${result.applicationDirectory}`);
		console.log(
			`URL: ${result.url ?? "(not started)"}   pid=${child?.pid ?? "-"}`,
		);
		for (const check of result.checks) {
			console.log(
				`[${check.ok ? "PASS" : check.required ? "FAIL" : "WARN"}] ${check.id} — ${check.detail}`,
			);
		}
		for (const warning of result.warnings) console.log(`[WARN] ${warning}`);
		console.log(
			`Result: ${result.ok ? "PASS" : "FAIL"} — ${result.checks.length} checks, ${requiredFailed.length} required failed, ${result.durationMs} ms`,
		);
		if (!result.ok && result.host?.logTail) {
			console.log("--- host log tail ---");
			console.log(result.host.logTail);
		}
	}
	process.exitCode = result.ok ? 0 : 1;
	return result;
}

main().catch((error) => {
	console.error(
		`browser-host-smoke: internal error: ${error?.stack ?? error}`,
	);
	process.exitCode = 1;
});
