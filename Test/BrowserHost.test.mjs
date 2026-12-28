/**
 * # Maintain/Test/BrowserHost.test.mjs: static browser host path mapping and HTTP smoke
 *
 * Authored-only test; run with `node --test Element/Maintain/Test/BrowserHost.test.mjs`.
 */

import assert from "node:assert/strict";

import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";

import { tmpdir } from "node:os";

import { dirname, join } from "node:path";

import test from "node:test";

import {
	CreateServer,
	MapPath,
	ParseArguments,
} from "../Configuration/Source/Build/Driver/CLI/Stage/Browser/Serve.mjs";

const Write = (Root, Relative, Text) => {
	const At = join(Root, Relative);

	mkdirSync(dirname(At), { recursive: true });

	writeFileSync(At, Text);
};

test("maps the root and the compiled worker host to their staged trees", () => {
	assert.deepEqual(MapPath("/"), [{ Base: "Host", Relative: "index.html" }]);

	assert.deepEqual(
		MapPath(
			"/Static/Application/vs/workbench/api/worker/extensionHostWorkerMain.js",
		),

		[
			{
				Base: "Tree",
				Relative:
					"out/vs/workbench/api/worker/extensionHostWorkerMain.js",
			},
		],
	);

	assert.deepEqual(
		MapPath(
			"/Static/Application/vs/workbench/services/extensions/worker/webWorkerExtensionHostIframe.html",
		),

		[
			{
				Base: "Tree",
				Relative:
					"out/vs/workbench/services/extensions/worker/webWorkerExtensionHostIframe.html",
			},
		],
	);
});

test("maps RestBundle, bundled Static assets, Worker runtime and Rest aliases", () => {
	assert.deepEqual(MapPath("/RestBundle/browser/workbench.entry.js"), [
		{ Base: "Host", Relative: "RestBundle/browser/workbench.entry.js" },
	]);

	assert.deepEqual(MapPath("/Static/Bundled/browser/workbench-abc.js"), [
		{ Base: "Host", Relative: "Static/Bundled/browser/workbench-abc.js" },
	]);

	assert.deepEqual(MapPath("/Worker.js"), [
		{ Base: "Host", Relative: "Worker.js" },
	]);

	assert.deepEqual(MapPath("/vs/code/browser/workbench/workbench.js"), [
		{
			Base: "Tree",
			Relative: "out/vs/code/browser/workbench/workbench.js",
		},
	]);

	assert.deepEqual(MapPath("/serve.js"), []);

	assert.deepEqual(MapPath("/Host/index.html"), []);

	assert.deepEqual(
		MapPath("/out/vs/workbench/api/worker/extensionHostWorker.js"),
		[],
	);

	assert.deepEqual(MapPath("/rewrite/anything.json"), []);

	assert.deepEqual(
		MapPath("/Static/Application/extensions/git/package.json"),
		[{ Base: "Tree", Relative: "extensions/git/package.json" }],
	);

	assert.deepEqual(MapPath("/Static/Application/product.json"), [
		{ Base: "Tree", Relative: "product.json" },
	]);

	assert.deepEqual(
		MapPath("/Static/node_modules/@xterm/xterm/package.json"),
		[{ Base: "Tree", Relative: "node_modules/@xterm/xterm/package.json" }],
	);

	assert.deepEqual(MapPath("/Static/extensions/git/package.json"), [
		{ Base: "Tree", Relative: "extensions/git/package.json" },
	]);
});

test("parses host and port and ignores Rest server smoke flags", () => {
	assert.deepEqual(
		ParseArguments([
			"--start-server",
			"--host",
			"127.0.0.1",
			"--port",
			"39481",
			"--without-connection-token",
			"--accept-server-license-terms",
			"--server-data-dir",
			"tmp",
		]),

		{ Host: "127.0.0.1", Port: 39481 },
	);

	assert.deepEqual(ParseArguments(["--host=0.0.0.0", "--port=8080"]), {
		Host: "0.0.0.0",
		Port: 8080,
	});

	assert.deepEqual(ParseArguments([]), { Host: "127.0.0.1", Port: 3000 });
});

test("serves the Sky page, the browser bundle and the compiled worker host", async () => {
	const Root = mkdtempSync(join(tmpdir(), "land-browser-host-"));

	Write(Root, "Host/index.html", "<!doctype html><title>Land</title>");

	Write(Root, "Host/RestBundle/browser/workbench.entry.js", "export {};");

	Write(
		Root,
		"out/vs/workbench/api/worker/extensionHostWorkerMain.js",
		"export {};",
	);

	const Server = CreateServer({ Root });

	await new Promise((Done) => Server.listen(0, "127.0.0.1", Done));

	const Address = Server.address();

	const Base = `http://127.0.0.1:${Address.port}`;

	try {
		const Page = await fetch(`${Base}/`);

		assert.equal(Page.status, 200);

		assert.match(Page.headers.get("content-type"), /text\/html/);

		assert.match(await Page.text(), /<title>Land<\/title>/);

		const Bundle = await fetch(
			`${Base}/RestBundle/browser/workbench.entry.js`,
		);

		assert.equal(Bundle.status, 200);

		assert.match(Bundle.headers.get("content-type"), /text\/javascript/);

		const Worker = await fetch(
			`${Base}/Static/Application/vs/workbench/api/worker/extensionHostWorkerMain.js`,
		);

		assert.equal(Worker.status, 200);

		assert.equal(await Worker.text(), "export {};");

		const Head = await fetch(`${Base}/`, { method: "HEAD" });

		assert.equal(Head.status, 200);

		assert.equal(await Head.text(), "");

		const Missing = await fetch(`${Base}/missing.js`);

		assert.equal(Missing.status, 404);
	} finally {
		await new Promise((Done) => Server.close(Done));

		rmSync(Root, { force: true, recursive: true });
	}
});
